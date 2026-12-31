terraform {
  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "~> 5.0"
    }
  }
}

provider "aws" {
  region = "us-east-1"
}

# ---------------------------------------------------------
# 1. LOCALS - All 11 service names
# ---------------------------------------------------------
locals {
  domain_services = [
    "order-service", "inventory-service", "analytics",
    "payments", "product-catalog", "logistics", "supplier-management",
    "notifications", "user-management", "tenant-management"
  ]
  all_services = concat(["api-gateway"], local.domain_services)
}

# ---------------------------------------------------------
# 2. ECR REPOSITORIES (One per microservice)
# ---------------------------------------------------------
resource "aws_ecr_repository" "microservices" {
  for_each             = toset(local.all_services)
  name                 = "b2b-commerce-${each.key}"
  image_tag_mutability = "MUTABLE"
  force_delete         = true
}

# ---------------------------------------------------------
# 3. IAM ROLE FOR ECS TASK EXECUTION
# ---------------------------------------------------------
resource "aws_iam_role" "ecs_task_execution_role" {
  name = "commerce-ecs-execution-role"
  assume_role_policy = jsonencode({
    Version = "2012-10-17"
    Statement = [{
      Action    = "sts:AssumeRole"
      Effect    = "Allow"
      Principal = { Service = "ecs-tasks.amazonaws.com" }
    }]
  })
}

resource "aws_iam_role_policy_attachment" "ecs_task_execution_role_policy" {
  role       = aws_iam_role.ecs_task_execution_role.name
  policy_arn = "arn:aws:iam::aws:policy/service-role/AmazonECSTaskExecutionRolePolicy"
}

# ---------------------------------------------------------
# 4. MANAGED DATABASE (AWS RDS PostgreSQL)
# ---------------------------------------------------------
resource "aws_db_instance" "commerce_db" {
  identifier           = "b2b-commerce-prod"
  allocated_storage    = 50
  engine               = "postgres"
  engine_version       = "15.4"
  instance_class       = "db.t4g.medium"
  username             = "commerce_admin"
  password             = var.db_password
  publicly_accessible  = false
  skip_final_snapshot  = true
  vpc_security_group_ids = [aws_security_group.db_sg.id]
}

# ---------------------------------------------------------
# 5. MANAGED CACHE (AWS ElastiCache Redis)
# ---------------------------------------------------------
resource "aws_elasticache_cluster" "commerce_redis" {
  cluster_id           = "b2b-commerce-redis"
  engine               = "redis"
  node_type            = "cache.t4g.micro"
  num_cache_nodes      = 1
  parameter_group_name = "default.redis7"
  port                 = 6379
}

# ---------------------------------------------------------
# 6. SECURITY GROUP - Allow ECS to reach RDS
# ---------------------------------------------------------
resource "aws_security_group" "db_sg" {
  name        = "commerce-db-sg"
  description = "Allow inbound Postgres from ECS tasks"
  vpc_id      = data.aws_vpc.default.id

  ingress {
    from_port   = 5432
    to_port     = 5432
    protocol    = "tcp"
    cidr_blocks = ["10.0.0.0/8"]
  }

  egress {
    from_port   = 0
    to_port     = 0
    protocol    = "-1"
    cidr_blocks = ["0.0.0.0/0"]
  }
}

# ---------------------------------------------------------
# 7. ECS CLUSTER
# ---------------------------------------------------------
resource "aws_ecs_cluster" "commerce_cluster" {
  name = "b2b-commerce-cluster"

  setting {
    name  = "containerInsights"
    value = "enabled"
  }
}

# ---------------------------------------------------------
# 8. AWS CLOUD MAP (Internal DNS so services can talk to each other)
# ---------------------------------------------------------
resource "aws_service_discovery_private_dns_namespace" "internal" {
  name        = "commerce.internal"
  description = "Internal DNS for B2B Commerce microservices"
  vpc         = data.aws_vpc.default.id
}

resource "aws_service_discovery_service" "discovery" {
  for_each = toset(local.domain_services)
  name     = each.key

  dns_config {
    namespace_id = aws_service_discovery_private_dns_namespace.internal.id
    dns_records {
      ttl  = 10
      type = "A"
    }
  }
}

# ---------------------------------------------------------
# 9. ECS TASK DEFINITIONS + SERVICES - Domain Microservices
# ---------------------------------------------------------
resource "aws_ecs_task_definition" "domain_services" {
  for_each                 = toset(local.domain_services)
  family                   = each.key
  network_mode             = "awsvpc"
  requires_compatibilities = ["FARGATE"]
  cpu                      = 256
  memory                   = 512
  execution_role_arn       = aws_iam_role.ecs_task_execution_role.arn

  container_definitions = jsonencode([{
    name      = each.key
    image     = "${aws_ecr_repository.microservices[each.key].repository_url}:latest"
    essential = true
    portMappings = [{
      containerPort = 8000
      hostPort      = 8000
      protocol      = "tcp"
    }]
    environment = [
      { name = "PORT", value = "8000" },
      {
        name  = "DATABASE_URL"
        value = "postgres://commerce_admin:${var.db_password}@${aws_db_instance.commerce_db.endpoint}/commerce_${replace(each.key, "-", "_")}"
      },
      {
        name  = "REDIS_URL"
        value = "redis://${aws_elasticache_cluster.commerce_redis.cache_nodes[0].address}:6379"
      }
    ]
    logConfiguration = {
      logDriver = "awslogs"
      options = {
        awslogs-group         = "/ecs/b2b-commerce/${each.key}"
        awslogs-region        = "us-east-1"
        awslogs-stream-prefix = "ecs"
      }
    }
  }])
}

resource "aws_ecs_service" "domain_services" {
  for_each        = toset(local.domain_services)
  name            = each.key
  cluster         = aws_ecs_cluster.commerce_cluster.id
  task_definition = aws_ecs_task_definition.domain_services[each.key].arn
  desired_count   = 1
  launch_type     = "FARGATE"

  network_configuration {
    subnets          = data.aws_subnets.default.ids
    assign_public_ip = true
    security_groups  = [aws_security_group.db_sg.id]
  }

  service_registries {
    registry_arn = aws_service_discovery_service.discovery[each.key].arn
  }

  depends_on = [aws_iam_role_policy_attachment.ecs_task_execution_role_policy]
}

# ---------------------------------------------------------
# 10. ECS TASK DEFINITION + SERVICE - API Gateway
#     (Gets internal Cloud Map URLs for all services)
# ---------------------------------------------------------
resource "aws_ecs_task_definition" "api_gateway" {
  family                   = "api-gateway"
  network_mode             = "awsvpc"
  requires_compatibilities = ["FARGATE"]
  cpu                      = 512
  memory                   = 1024
  execution_role_arn       = aws_iam_role.ecs_task_execution_role.arn

  container_definitions = jsonencode([{
    name      = "api-gateway"
    image     = "${aws_ecr_repository.microservices["api-gateway"].repository_url}:latest"
    essential = true
    portMappings = [{
      containerPort = 8000
      hostPort      = 8000
      protocol      = "tcp"
    }]
    environment = [
      { name = "PORT",                    value = "8000" },
      { name = "DATABASE_URL",            value = "postgres://commerce_admin:${var.db_password}@${aws_db_instance.commerce_db.endpoint}/commerce_api_gateway" },
      { name = "REDIS_URL",               value = "redis://${aws_elasticache_cluster.commerce_redis.cache_nodes[0].address}:6379" },
      { name = "ORDER_SERVICE_URL",       value = "http://order-service.commerce.internal:8000" },
      { name = "INVENTORY_SERVICE_URL",   value = "http://inventory-service.commerce.internal:8000" },
      { name = "ANALYTICS_SERVICE_URL",   value = "http://analytics.commerce.internal:8000" },
      { name = "PAYMENTS_SERVICE_URL",    value = "http://payments.commerce.internal:8000" },
      { name = "PRODUCT_SERVICE_URL",     value = "http://product-catalog.commerce.internal:8000" },
      { name = "LOGISTICS_SERVICE_URL",   value = "http://logistics.commerce.internal:8000" },
      { name = "SUPPLIER_SERVICE_URL",    value = "http://supplier-management.commerce.internal:8000" },
      { name = "NOTIFICATIONS_SERVICE_URL", value = "http://notifications.commerce.internal:8000" },
      { name = "USER_SERVICE_URL",        value = "http://user-management.commerce.internal:8000" },
      { name = "TENANT_SERVICE_URL",      value = "http://tenant-management.commerce.internal:8000" }
    ]
    logConfiguration = {
      logDriver = "awslogs"
      options = {
        awslogs-group         = "/ecs/b2b-commerce/api-gateway"
        awslogs-region        = "us-east-1"
        awslogs-stream-prefix = "ecs"
      }
    }
  }])
}

resource "aws_ecs_service" "api_gateway" {
  name            = "api-gateway"
  cluster         = aws_ecs_cluster.commerce_cluster.id
  task_definition = aws_ecs_task_definition.api_gateway.arn
  desired_count   = 2
  launch_type     = "FARGATE"

  network_configuration {
    subnets          = data.aws_subnets.default.ids
    assign_public_ip = true
    security_groups  = [aws_security_group.db_sg.id]
  }

  depends_on = [
    aws_iam_role_policy_attachment.ecs_task_execution_role_policy,
    aws_ecs_service.domain_services
  ]
}

# ---------------------------------------------------------
# 11. CLOUDWATCH LOG GROUPS (One per service)
# ---------------------------------------------------------
resource "aws_cloudwatch_log_group" "service_logs" {
  for_each          = toset(local.all_services)
  name              = "/ecs/b2b-commerce/${each.key}"
  retention_in_days = 30
}

# ---------------------------------------------------------
# VARIABLES & DATA SOURCES
# ---------------------------------------------------------
variable "db_password" {
  description = "The master password for the RDS PostgreSQL instance"
  type        = string
  sensitive   = true
}

data "aws_vpc" "default" {
  default = true
}

data "aws_subnets" "default" {
  filter {
    name   = "vpc-id"
    values = [data.aws_vpc.default.id]
  }
}

# ---------------------------------------------------------
# OUTPUTS (Shown after terraform apply)
# ---------------------------------------------------------
output "api_gateway_ecr_url" {
  value = aws_ecr_repository.microservices["api-gateway"].repository_url
}

output "rds_endpoint" {
  value     = aws_db_instance.commerce_db.endpoint
  sensitive = true
}

output "redis_endpoint" {
  value = aws_elasticache_cluster.commerce_redis.cache_nodes[0].address
}

output "ecs_cluster_name" {
  value = aws_ecs_cluster.commerce_cluster.name
}
