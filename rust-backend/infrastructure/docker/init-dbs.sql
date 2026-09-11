-- This script runs automatically when the Postgres container starts.
-- It creates isolated logical databases for every microservice, permanently
-- solving the _sqlx_migrations VersionMissing crashes!

CREATE DATABASE commerce_api_gateway;
CREATE DATABASE commerce_order_service;
CREATE DATABASE commerce_inventory_service;
CREATE DATABASE commerce_analytics;
CREATE DATABASE commerce_logistics;
CREATE DATABASE commerce_payments;
CREATE DATABASE commerce_notifications;
CREATE DATABASE commerce_product_catalog;
CREATE DATABASE commerce_supplier_management;
CREATE DATABASE commerce_tenant_management;
CREATE DATABASE commerce_user_management;
