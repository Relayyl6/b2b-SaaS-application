-- ============================================================================
-- COMPLETE UPGRADED DATABASE SCHEMA - V3 ENHANCED TRIAGE SYSTEM
-- With Sentiment Analysis & Satisfaction Scoring
-- ============================================================================

-- ============================================================================
-- 1. Enhanced Core Triage Table
-- ============================================================================

CREATE TABLE ai_ticket_triage (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    ticket_id UUID NOT NULL,
    category VARCHAR(100) NOT NULL,
    sub_category VARCHAR(100),
    priority VARCHAR(50) NOT NULL,
    assigned_team VARCHAR(100) NOT NULL,
    confidence FLOAT NOT NULL,
    suggested_response TEXT,
    matched_keywords JSONB,
    
    -- NEW: Sentiment Analysis Fields
    sentiment_type VARCHAR(50) NOT NULL DEFAULT 'neutral', -- very_negative, negative, neutral, positive, very_positive
    sentiment_score FLOAT NOT NULL DEFAULT 0.0, -- Range: -1 to 1
    sentiment_confidence FLOAT NOT NULL DEFAULT 0.0, -- Range: 0 to 1
    key_emotions JSONB, -- Array of detected emotions
    urgent_keywords JSONB, -- Array of urgent keywords detected
    
    -- NEW: Satisfaction Score Fields
    satisfaction_level VARCHAR(50) NOT NULL DEFAULT 'neutral', -- very_low, low, neutral, high, very_high
    satisfaction_score FLOAT NOT NULL DEFAULT 50.0, -- Range: 0 to 100
    satisfaction_factors JSONB, -- Detailed breakdown of satisfaction factors
    satisfaction_trend VARCHAR(50) DEFAULT 'stable', -- improving, declining, stable
    
    -- Metadata
    model_version VARCHAR(50),
    processing_time_ms INT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Indexes for ai_ticket_triage
CREATE INDEX idx_triage_tenant_priority ON ai_ticket_triage (tenant_id, priority);
CREATE INDEX idx_triage_category ON ai_ticket_triage (category);
CREATE INDEX idx_triage_created_at ON ai_ticket_triage (created_at DESC);
CREATE INDEX idx_triage_ticket_id ON ai_ticket_triage (ticket_id);
CREATE INDEX idx_triage_assigned_team ON ai_ticket_triage (assigned_team);
CREATE INDEX idx_triage_sentiment_type ON ai_ticket_triage (sentiment_type);
CREATE INDEX idx_triage_sentiment_score ON ai_ticket_triage (sentiment_score DESC);
CREATE INDEX idx_triage_satisfaction_level ON ai_ticket_triage (satisfaction_level);
CREATE INDEX idx_triage_satisfaction_score ON ai_ticket_triage (satisfaction_score DESC);
CREATE INDEX idx_triage_tenant_sentiment ON ai_ticket_triage (tenant_id, sentiment_type);
CREATE INDEX idx_triage_tenant_satisfaction ON ai_ticket_triage (tenant_id, satisfaction_level);

-- ============================================================================
-- 2. Support Categories Configuration
-- ============================================================================

CREATE TABLE support_categories (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    name VARCHAR(100) NOT NULL,
    description TEXT,
    sub_categories JSONB, -- Array of sub-category names
    assigned_team VARCHAR(100) NOT NULL,
    priority VARCHAR(50) NOT NULL DEFAULT 'medium',
    keywords JSONB, -- Array of keywords for matching
    sla_hours INT NOT NULL DEFAULT 24,
    active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, name)
);

CREATE INDEX idx_categories_tenant ON support_categories (tenant_id);
CREATE INDEX idx_categories_active ON support_categories (active);
CREATE INDEX idx_categories_team ON support_categories (assigned_team);

-- ============================================================================
-- 3. Enhanced Tickets Table
-- ============================================================================

CREATE TABLE tickets (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    customer_id UUID NOT NULL,
    body TEXT NOT NULL,
    category VARCHAR(100),
    sub_category VARCHAR(100),
    priority VARCHAR(50),
    assigned_team VARCHAR(100),
    assigned_agent_id UUID,
    status VARCHAR(50) NOT NULL DEFAULT 'open', -- open, in_progress, resolved, closed
    
    -- NEW: Sentiment & Satisfaction Scores
    sentiment_score FLOAT,
    satisfaction_score FLOAT,
    sentiment_type VARCHAR(50),
    satisfaction_level VARCHAR(50),
    
    -- SLA & Timing
    sla_deadline TIMESTAMPTZ,
    first_response_at TIMESTAMPTZ,
    resolved_at TIMESTAMPTZ,
    closed_at TIMESTAMPTZ,
    
    -- Metadata
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    metadata JSONB
);

CREATE INDEX idx_tickets_tenant ON tickets (tenant_id);
CREATE INDEX idx_tickets_status ON tickets (status);
CREATE INDEX idx_tickets_priority ON tickets (priority);
CREATE INDEX idx_tickets_agent ON tickets (assigned_agent_id);
CREATE INDEX idx_tickets_sla ON tickets (sla_deadline) WHERE status IN ('open', 'in_progress');
CREATE INDEX idx_tickets_created ON tickets (created_at DESC);
CREATE INDEX idx_tickets_customer ON tickets (customer_id);
CREATE INDEX idx_tickets_sentiment_score ON tickets (sentiment_score DESC);
CREATE INDEX idx_tickets_satisfaction_score ON tickets (satisfaction_score DESC);
CREATE INDEX idx_tickets_tenant_sentiment ON tickets (tenant_id, sentiment_type);
CREATE INDEX idx_tickets_tenant_satisfaction ON tickets (tenant_id, satisfaction_level);

-- ============================================================================
-- 4. Sentiment Analysis History
-- ============================================================================

CREATE TABLE sentiment_analysis_history (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    ticket_id UUID NOT NULL REFERENCES tickets(id),
    sentiment_type VARCHAR(50) NOT NULL,
    sentiment_score FLOAT NOT NULL,
    sentiment_confidence FLOAT NOT NULL,
    key_emotions JSONB,
    urgent_keywords JSONB,
    analysis_timestamp TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_sentiment_history_tenant ON sentiment_analysis_history (tenant_id);
CREATE INDEX idx_sentiment_history_ticket ON sentiment_analysis_history (ticket_id);
CREATE INDEX idx_sentiment_history_timestamp ON sentiment_analysis_history (analysis_timestamp DESC);
CREATE INDEX idx_sentiment_history_sentiment_type ON sentiment_analysis_history (sentiment_type);

-- ============================================================================
-- 5. Satisfaction Score History
-- ============================================================================

CREATE TABLE satisfaction_score_history (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    ticket_id UUID NOT NULL REFERENCES tickets(id),
    satisfaction_level VARCHAR(50) NOT NULL,
    satisfaction_score FLOAT NOT NULL,
    satisfaction_factors JSONB,
    satisfaction_trend VARCHAR(50),
    measurement_timestamp TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_satisfaction_history_tenant ON satisfaction_score_history (tenant_id);
CREATE INDEX idx_satisfaction_history_ticket ON satisfaction_score_history (ticket_id);
CREATE INDEX idx_satisfaction_history_timestamp ON satisfaction_score_history (measurement_timestamp DESC);
CREATE INDEX idx_satisfaction_history_level ON satisfaction_score_history (satisfaction_level);

-- ============================================================================
-- 6. Sentiment-Based Escalation Rules
-- ============================================================================

CREATE TABLE sentiment_escalation_rules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    sentiment_type VARCHAR(50) NOT NULL,
    min_score FLOAT NOT NULL,
    max_score FLOAT NOT NULL,
    escalate_to_team VARCHAR(100),
    escalate_priority VARCHAR(50),
    response_template_id UUID,
    active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, sentiment_type, min_score, max_score)
);

CREATE INDEX idx_escalation_tenant ON sentiment_escalation_rules (tenant_id);
CREATE INDEX idx_escalation_sentiment ON sentiment_escalation_rules (sentiment_type);
CREATE INDEX idx_escalation_active ON sentiment_escalation_rules (active);

-- ============================================================================
-- 7. Customer Sentiment Profile
-- ============================================================================

CREATE TABLE customer_sentiment_profile (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    customer_id UUID NOT NULL,
    avg_sentiment_score FLOAT NOT NULL DEFAULT 0.0,
    avg_satisfaction_score FLOAT NOT NULL DEFAULT 50.0,
    total_tickets INT NOT NULL DEFAULT 0,
    very_negative_count INT DEFAULT 0,
    negative_count INT DEFAULT 0,
    neutral_count INT DEFAULT 0,
    positive_count INT DEFAULT 0,
    very_positive_count INT DEFAULT 0,
    last_sentiment_type VARCHAR(50),
    sentiment_trend VARCHAR(50) DEFAULT 'stable',
    is_vip BOOLEAN DEFAULT false,
    is_new BOOLEAN DEFAULT false,
    risk_level VARCHAR(50) DEFAULT 'low', -- low, medium, high, critical
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, customer_id)
);

CREATE INDEX idx_customer_profile_tenant ON customer_sentiment_profile (tenant_id);
CREATE INDEX idx_customer_profile_customer ON customer_sentiment_profile (customer_id);
CREATE INDEX idx_customer_profile_risk_level ON customer_sentiment_profile (risk_level);
CREATE INDEX idx_customer_profile_sentiment_trend ON customer_sentiment_profile (sentiment_trend);

-- ============================================================================
-- 8. Triage Audit Log (Enhanced)
-- ============================================================================

CREATE TABLE ai_triage_log (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    ticket_id UUID NOT NULL,
    action VARCHAR(100) NOT NULL,
    details JSONB,
    sentiment_score FLOAT,
    satisfaction_score FLOAT,
    ip_address INET,
    user_agent TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_triage_log_tenant ON ai_triage_log (tenant_id);
CREATE INDEX idx_triage_log_ticket ON ai_triage_log (ticket_id);
CREATE INDEX idx_triage_log_action ON ai_triage_log (action);
CREATE INDEX idx_triage_log_created ON ai_triage_log (created_at DESC);

-- ============================================================================
-- 9. Support Response Templates (Enhanced)
-- ============================================================================

CREATE TABLE support_response_templates (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    category_id UUID NOT NULL REFERENCES support_categories(id),
    sentiment_type VARCHAR(50), -- Optional: specific template for sentiment type
    template_content TEXT NOT NULL,
    priority INT NOT NULL DEFAULT 0,
    active BOOLEAN NOT NULL DEFAULT true,
    created_by UUID,
    updated_by UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_templates_tenant ON support_response_templates (tenant_id);
CREATE INDEX idx_templates_category ON support_response_templates (category_id);
CREATE INDEX idx_templates_sentiment ON support_response_templates (sentiment_type);
CREATE INDEX idx_templates_active ON support_response_templates (active);

-- ============================================================================
-- 10. Agent Assignment History
-- ============================================================================

CREATE TABLE agent_assignments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    ticket_id UUID NOT NULL REFERENCES tickets(id),
    agent_id UUID NOT NULL,
    assigned_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    unassigned_at TIMESTAMPTZ,
    reason TEXT,
    metadata JSONB
);

CREATE INDEX idx_assignments_tenant ON agent_assignments (tenant_id);
CREATE INDEX idx_assignments_ticket ON agent_assignments (ticket_id);
CREATE INDEX idx_assignments_agent ON agent_assignments (agent_id);
CREATE INDEX idx_assignments_active ON agent_assignments (assigned_at) WHERE unassigned_at IS NULL;

-- ============================================================================
-- 11. SLA Breach Tracking (Enhanced)
-- ============================================================================

CREATE TABLE sla_breaches (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    ticket_id UUID NOT NULL REFERENCES tickets(id),
    sla_type VARCHAR(50) NOT NULL, -- 'response', 'resolution'
    breached_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    resolved_at TIMESTAMPTZ,
    severity VARCHAR(50) NOT NULL,
    sentiment_score FLOAT,
    satisfaction_score FLOAT,
    metadata JSONB
);

CREATE INDEX idx_sla_tenant ON sla_breaches (tenant_id);
CREATE INDEX idx_sla_ticket ON sla_breaches (ticket_id);
CREATE INDEX idx_sla_breached ON sla_breaches (breached_at DESC);

-- ============================================================================
-- 12. Ticket Escalations
-- ============================================================================

CREATE TABLE ticket_escalations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    ticket_id UUID NOT NULL REFERENCES tickets(id),
    escalated_from VARCHAR(100),
    escalated_to VARCHAR(100),
    reason TEXT,
    escalated_by UUID,
    escalated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    resolved_at TIMESTAMPTZ,
    metadata JSONB
);

CREATE INDEX idx_escalations_tenant ON ticket_escalations (tenant_id);
CREATE INDEX idx_escalations_ticket ON ticket_escalations (ticket_id);

-- ============================================================================
-- 13. Model Performance Tracking (Enhanced)
-- ============================================================================

CREATE TABLE model_performance (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    model_version VARCHAR(50) NOT NULL,
    total_predictions BIGINT NOT NULL DEFAULT 0,
    accurate_predictions BIGINT NOT NULL DEFAULT 0,
    avg_confidence FLOAT,
    avg_latency_ms FLOAT,
    avg_sentiment_score FLOAT,
    avg_satisfaction_score FLOAT,
    sentiment_prediction_accuracy FLOAT,
    satisfaction_prediction_accuracy FLOAT,
    date DATE NOT NULL DEFAULT CURRENT_DATE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, model_version, date)
);

CREATE INDEX idx_model_performance_tenant ON model_performance (tenant_id);
CREATE INDEX idx_model_performance_date ON model_performance (date DESC);

-- ============================================================================
-- 14. Ticket Feedback (User Corrections)
-- ============================================================================

CREATE TABLE ticket_feedback (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    ticket_id UUID NOT NULL REFERENCES tickets(id),
    original_category VARCHAR(100),
    corrected_category VARCHAR(100),
    original_priority VARCHAR(50),
    corrected_priority VARCHAR(50),
    original_sentiment_type VARCHAR(50),
    corrected_sentiment_type VARCHAR(50),
    feedback_type VARCHAR(50) NOT NULL, -- 'category', 'priority', 'sentiment', 'satisfaction'
    feedback_text TEXT,
    submitted_by UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_feedback_tenant ON ticket_feedback (tenant_id);
CREATE INDEX idx_feedback_ticket ON ticket_feedback (ticket_id);
CREATE INDEX idx_feedback_created ON ticket_feedback (created_at DESC);

-- ============================================================================
-- 15. Notification Queue (Enhanced)
-- ============================================================================

CREATE TABLE notification_queue (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    ticket_id UUID NOT NULL REFERENCES tickets(id),
    recipient_type VARCHAR(50) NOT NULL, -- 'team', 'agent', 'customer'
    recipient_id UUID,
    notification_type VARCHAR(50) NOT NULL, -- 'routing', 'escalation', 'sla_warning'
    message TEXT NOT NULL,
    channel VARCHAR(50) NOT NULL, -- 'email', 'sms', 'push', 'in_app'
    status VARCHAR(50) NOT NULL DEFAULT 'pending',
    sent_at TIMESTAMPTZ,
    delivered_at TIMESTAMPTZ,
    error_message TEXT,
    retry_count INT NOT NULL DEFAULT 0,
    sentiment_sensitive BOOLEAN DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    scheduled_at TIMESTAMPTZ
);

CREATE INDEX idx_notifications_tenant ON notification_queue (tenant_id);
CREATE INDEX idx_notifications_ticket ON notification_queue (ticket_id);
CREATE INDEX idx_notifications_status ON notification_queue (status);
CREATE INDEX idx_notifications_scheduled ON notification_queue (scheduled_at) WHERE status = 'pending';

-- ============================================================================
-- 16. Category Statistics (Enhanced)
-- ============================================================================

CREATE TABLE support_category_stats (
    category_id UUID NOT NULL REFERENCES support_categories(id),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    ticket_count BIGINT NOT NULL DEFAULT 0,
    avg_response_time FLOAT,
    avg_resolution_time FLOAT,
    avg_confidence FLOAT,
    avg_sentiment_score FLOAT,
    avg_satisfaction_score FLOAT,
    high_priority_count BIGINT DEFAULT 0,
    medium_priority_count BIGINT DEFAULT 0,
    low_priority_count BIGINT DEFAULT 0,
    very_negative_count BIGINT DEFAULT 0,
    negative_count BIGINT DEFAULT 0,
    neutral_count BIGINT DEFAULT 0,
    positive_count BIGINT DEFAULT 0,
    very_positive_count BIGINT DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (category_id, tenant_id)
);

CREATE INDEX idx_stats_category ON support_category_stats (category_id);
CREATE INDEX idx_stats_tenant ON support_category_stats (tenant_id);

-- ============================================================================
-- 17. Performance Views
-- ============================================================================

-- View: Team Performance Dashboard (Enhanced with Sentiment & Satisfaction)
CREATE VIEW team_performance_dashboard AS
SELECT 
    t.assigned_team,
    COUNT(DISTINCT t.id) as total_tickets,
    COUNT(DISTINCT CASE WHEN t.status = 'resolved' THEN t.id END) as resolved_tickets,
    COUNT(DISTINCT CASE WHEN t.status = 'open' THEN t.id END) as open_tickets,
    AVG(EXTRACT(EPOCH FROM (t.resolved_at - t.created_at))) / 3600 as avg_resolution_hours,
    AVG(EXTRACT(EPOCH FROM (t.first_response_at - t.created_at))) / 60 as avg_response_minutes,
    COUNT(DISTINCT CASE WHEN t.priority = 'critical' THEN t.id END) as critical_tickets,
    COUNT(DISTINCT CASE WHEN t.priority = 'high' THEN t.id END) as high_tickets,
    AVG(tr.confidence) as avg_confidence,
    AVG(tr.sentiment_score) as avg_sentiment_score,
    AVG(tr.satisfaction_score) as avg_satisfaction_score,
    COUNT(DISTINCT CASE WHEN tr.sentiment_type = 'very_negative' THEN t.id END) as very_negative_tickets,
    COUNT(DISTINCT CASE WHEN tr.sentiment_type = 'negative' THEN t.id END) as negative_tickets
FROM tickets t
LEFT JOIN ai_ticket_triage tr ON tr.ticket_id = t.id
WHERE t.created_at > NOW() - INTERVAL '30 days'
GROUP BY t.assigned_team
HAVING t.assigned_team IS NOT NULL;

-- View: Category Performance (Enhanced)
CREATE VIEW category_performance AS
SELECT 
    c.name as category_name,
    COUNT(DISTINCT t.id) as ticket_count,
    AVG(EXTRACT(EPOCH FROM (t.resolved_at - t.created_at))) / 3600 as avg_resolution_hours,
    AVG(tr.confidence) as avg_confidence,
    AVG(tr.sentiment_score) as avg_sentiment_score,
    AVG(tr.satisfaction_score) as avg_satisfaction_score,
    SUM(CASE WHEN t.priority = 'critical' THEN 1 ELSE 0 END) as critical_count,
    SUM(CASE WHEN t.priority = 'high' THEN 1 ELSE 0 END) as high_count,
    SUM(CASE WHEN t.priority = 'medium' THEN 1 ELSE 0 END) as medium_count,
    SUM(CASE WHEN t.priority = 'low' THEN 1 ELSE 0 END) as low_count,
    SUM(CASE WHEN tr.sentiment_type = 'very_negative' THEN 1 ELSE 0 END) as very_negative_count,
    SUM(CASE WHEN tr.sentiment_type = 'negative' THEN 1 ELSE 0 END) as negative_count,
    SUM(CASE WHEN tr.sentiment_type = 'very_positive' THEN 1 ELSE 0 END) as very_positive_count
FROM support_categories c
LEFT JOIN tickets t ON t.category = c.id::text
LEFT JOIN ai_ticket_triage tr ON tr.ticket_id = t.id
WHERE c.active = true
GROUP BY c.name
ORDER BY ticket_count DESC;

-- View: SLA Compliance
CREATE VIEW sla_compliance AS
SELECT 
    t.assigned_team,
    COUNT(*) as total_tickets,
    COUNT(CASE WHEN t.resolved_at <= t.sla_deadline THEN 1 END) as met_sla,
    (COUNT(CASE WHEN t.resolved_at <= t.sla_deadline THEN 1 END)::float / COUNT(*)::float) * 100 as compliance_rate,
    AVG(EXTRACT(EPOCH FROM (t.sla_deadline - t.created_at))) / 3600 as avg_sla_hours,
    AVG(tr.sentiment_score) as avg_sentiment_score,
    AVG(tr.satisfaction_score) as avg_satisfaction_score
FROM tickets t
LEFT JOIN ai_ticket_triage tr ON tr.ticket_id = t.id
WHERE t.status = 'resolved' AND t.created_at > NOW() - INTERVAL '30 days'
GROUP BY t.assigned_team
HAVING t.assigned_team IS NOT NULL;

-- View: Sentiment Analysis Dashboard
CREATE VIEW sentiment_analysis_dashboard AS
SELECT 
    DATE_TRUNC('day', tr.created_at) as date,
    tr.sentiment_type,
    COUNT(*) as count,
    AVG(tr.sentiment_score) as avg_score,
    AVG(tr.satisfaction_score) as avg_satisfaction,
    COUNT(DISTINCT tr.tenant_id) as affected_tenants
FROM ai_ticket_triage tr
WHERE tr.created_at > NOW() - INTERVAL '30 days'
GROUP BY DATE_TRUNC('day', tr.created_at), tr.sentiment_type
ORDER BY date DESC;

-- View: High-Risk Customer Analysis
CREATE VIEW high_risk_customers AS
SELECT 
    csp.customer_id,
    csp.tenant_id,
    csp.total_tickets,
    csp.avg_sentiment_score,
    csp.avg_satisfaction_score,
    csp.risk_level,
    csp.sentiment_trend,
    csp.very_negative_count + csp.negative_count as negative_ticket_count,
    (csp.very_negative_count + csp.negative_count)::float / 
        NULLIF(csp.total_tickets, 0)::float * 100 as negative_rate
FROM customer_sentiment_profile csp
WHERE csp.risk_level IN ('high', 'critical')
ORDER BY csp.risk_level DESC, csp.avg_sentiment_score ASC;

-- ============================================================================
-- 18. Triggers for Auto-updates
-- ============================================================================

-- Trigger: Update category stats on new triage
CREATE OR REPLACE FUNCTION update_category_stats_enhanced()
RETURNS TRIGGER AS $$
BEGIN
    INSERT INTO support_category_stats (
        category_id, tenant_id, ticket_count, avg_sentiment_score, avg_satisfaction_score,
        very_negative_count, negative_count, neutral_count, positive_count, very_positive_count, created_at, updated_at
    )
    SELECT 
        (SELECT id FROM support_categories WHERE name = NEW.category AND tenant_id = NEW.tenant_id),
        NEW.tenant_id,
        1,
        NEW.sentiment_score,
        NEW.satisfaction_score,
        CASE WHEN NEW.sentiment_type = 'very_negative' THEN 1 ELSE 0 END,
        CASE WHEN NEW.sentiment_type = 'negative' THEN 1 ELSE 0 END,
        CASE WHEN NEW.sentiment_type = 'neutral' THEN 1 ELSE 0 END,
        CASE WHEN NEW.sentiment_type = 'positive' THEN 1 ELSE 0 END,
        CASE WHEN NEW.sentiment_type = 'very_positive' THEN 1 ELSE 0 END,
        NOW(),
        NOW()
    ON CONFLICT (category_id, tenant_id) 
    DO UPDATE SET 
        ticket_count = support_category_stats.ticket_count + 1,
        avg_sentiment_score = (support_category_stats.avg_sentiment_score * support_category_stats.ticket_count + EXCLUDED.avg_sentiment_score) / (support_category_stats.ticket_count + 1),
        avg_satisfaction_score = (support_category_stats.avg_satisfaction_score * support_category_stats.ticket_count + EXCLUDED.avg_satisfaction_score) / (support_category_stats.ticket_count + 1),
        very_negative_count = support_category_stats.very_negative_count + EXCLUDED.very_negative_count,
        negative_count = support_category_stats.negative_count + EXCLUDED.negative_count,
        neutral_count = support_category_stats.neutral_count + EXCLUDED.neutral_count,
        positive_count = support_category_stats.positive_count + EXCLUDED.positive_count,
        very_positive_count = support_category_stats.very_positive_count + EXCLUDED.very_positive_count,
        updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER ticket_triage_stats_enhanced_trigger
AFTER INSERT ON ai_ticket_triage
FOR EACH ROW
EXECUTE FUNCTION update_category_stats_enhanced();

-- Trigger: Update customer sentiment profile
CREATE OR REPLACE FUNCTION update_customer_sentiment_profile()
RETURNS TRIGGER AS $$
BEGIN
    INSERT INTO customer_sentiment_profile (
        tenant_id, customer_id, avg_sentiment_score, avg_satisfaction_score, total_tickets,
        very_negative_count, negative_count, neutral_count, positive_count, very_positive_count,
        last_sentiment_type, risk_level, is_new, created_at, updated_at
    )
    SELECT 
        NEW.tenant_id,
        NEW.customer_id,
        NEW.sentiment_score,
        NEW.satisfaction_score,
        1,
        CASE WHEN NEW.sentiment_type = 'very_negative' THEN 1 ELSE 0 END,
        CASE WHEN NEW.sentiment_type = 'negative' THEN 1 ELSE 0 END,
        CASE WHEN NEW.sentiment_type = 'neutral' THEN 1 ELSE 0 END,
        CASE WHEN NEW.sentiment_type = 'positive' THEN 1 ELSE 0 END,
        CASE WHEN NEW.sentiment_type = 'very_positive' THEN 1 ELSE 0 END,
        NEW.sentiment_type,
        CASE 
            WHEN NEW.sentiment_score < -0.7 THEN 'critical'
            WHEN NEW.sentiment_score < -0.3 THEN 'high'
            WHEN NEW.sentiment_score < 0.0 THEN 'medium'
            ELSE 'low'
        END,
        true,
        NOW(),
        NOW()
    ON CONFLICT (tenant_id, customer_id)
    DO UPDATE SET
        avg_sentiment_score = (customer_sentiment_profile.avg_sentiment_score * customer_sentiment_profile.total_tickets + EXCLUDED.avg_sentiment_score) / (customer_sentiment_profile.total_tickets + 1),
        avg_satisfaction_score = (customer_sentiment_profile.avg_satisfaction_score * customer_sentiment_profile.total_tickets + EXCLUDED.avg_satisfaction_score) / (customer_sentiment_profile.total_tickets + 1),
        total_tickets = customer_sentiment_profile.total_tickets + 1,
        very_negative_count = customer_sentiment_profile.very_negative_count + EXCLUDED.very_negative_count,
        negative_count = customer_sentiment_profile.negative_count + EXCLUDED.negative_count,
        neutral_count = customer_sentiment_profile.neutral_count + EXCLUDED.neutral_count,
        positive_count = customer_sentiment_profile.positive_count + EXCLUDED.positive_count,
        very_positive_count = customer_sentiment_profile.very_positive_count + EXCLUDED.very_positive_count,
        last_sentiment_type = EXCLUDED.last_sentiment_type,
        is_new = false,
        risk_level = CASE 
            WHEN EXCLUDED.avg_sentiment_score < -0.7 THEN 'critical'
            WHEN EXCLUDED.avg_sentiment_score < -0.3 THEN 'high'
            WHEN EXCLUDED.avg_sentiment_score < 0.0 THEN 'medium'
            ELSE 'low'
        END,
        updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER customer_sentiment_profile_trigger
AFTER INSERT ON tickets
FOR EACH ROW
EXECUTE FUNCTION update_customer_sentiment_profile();

-- Trigger: Update ticket timestamps
CREATE OR REPLACE FUNCTION update_ticket_timestamps()
RETURNS TRIGGER AS $$
BEGIN
    IF NEW.status = 'resolved' AND OLD.status != 'resolved' THEN
        NEW.resolved_at = NOW();
    END IF;
    IF NEW.status = 'in_progress' AND OLD.status != 'in_progress' THEN
        NEW.first_response_at = NOW();
    END IF;
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER ticket_timestamps_trigger
BEFORE UPDATE ON tickets
FOR EACH ROW
EXECUTE FUNCTION update_ticket_timestamps();

-- ============================================================================
-- 19. Initial Seed Data
-- ============================================================================

-- Insert default categories
INSERT INTO support_categories (id, tenant_id, name, description, assigned_team, priority, keywords, sla_hours) 
VALUES
    (gen_random_uuid(), '00000000-0000-0000-0000-000000000000', 'compliance_documentation', 'Compliance and documentation issues', 'quality_assurance', 'high', '["certificate", "compliance", "documentation", "threading", "specification"]', 8),
    (gen_random_uuid(), '00000000-0000-0000-0000-000000000000', 'technical_issue', 'Technical problems and bugs', 'technical_support', 'high', '["bug", "error", "crash", "not working", "fail"]', 12),
    (gen_random_uuid(), '00000000-0000-0000-0000-000000000000', 'billing_inquiry', 'Billing and payment questions', 'billing_team', 'medium', '["invoice", "payment", "charge", "refund", "price"]', 24),
    (gen_random_uuid(), '00000000-0000-0000-0000-000000000000', 'general_inquiry', 'General questions and inquiries', 'general_support', 'low', '["question", "help", "information", "how to"]', 48),
    (gen_random_uuid(), '00000000-0000-0000-0000-000000000000', 'product_information', 'Product information and specifications', 'product_support', 'medium', '["specification", "feature", "compatibility", "details"]', 24)
ON CONFLICT DO NOTHING;

-- Insert sentiment-based escalation rules
INSERT INTO sentiment_escalation_rules (
    id, tenant_id, sentiment_type, min_score, max_score, escalate_to_team, escalate_priority, active
) VALUES
    (gen_random_uuid(), '00000000-0000-0000-0000-000000000000', 'very_negative', -1.0, -0.8, 'senior_support', 'critical', true),
    (gen_random_uuid(), '00000000-0000-0000-0000-000000000000', 'negative', -0.8, -0.3, 'general_support', 'high', true),
    (gen_random_uuid(), '00000000-0000-0000-0000-000000000000', 'neutral', -0.3, 0.3, 'general_support', 'medium', true),
    (gen_random_uuid(), '00000000-0000-0000-0000-000000000000', 'positive', 0.3, 0.8, 'general_support', 'low', true),
    (gen_random_uuid(), '00000000-0000-0000-0000-000000000000', 'very_positive', 0.8, 1.0, 'feedback_team', 'low', true)
ON CONFLICT DO NOTHING;

-- Insert sentiment-specific response templates
INSERT INTO support_response_templates (id, tenant_id, category_id, sentiment_type, template_content, priority, active)
SELECT 
    gen_random_uuid(),
    '00000000-0000-0000-0000-000000000000',
    c.id,
    'very_negative',
    'We sincerely apologize for the serious issues you''re experiencing. Your concern is our highest priority, and our senior support team will personally handle your case. We will resolve this as quickly as possible.',
    2,
    true
FROM support_categories c
WHERE c.name IN ('technical_issue', 'compliance_documentation')
ON CONFLICT DO NOTHING;

-- ============================================================================
-- 20. Migration Summary
-- ============================================================================

-- This comprehensive migration introduces:
-- 1. Sentiment analysis with score and type classification
-- 2. Satisfaction scoring with multi-factor analysis
-- 3. Customer sentiment profiling and risk assessment
-- 4. Sentiment-based escalation rules
-- 5. Enhanced tracking and analytics
-- 6. Automated sentiment trend monitoring
-- 7. Customer risk level management
-- 8. Sentiment-specific response templates
-- 9. Complete audit trail with sentiment data
-- 10. Advanced performance views and dashboards