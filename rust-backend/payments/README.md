# Payments Service

## Upcoming Implementations

### B2B Payments & AI Net Terms Integration
**The Gap**: We haven't implemented the Payment phase. In B2B, checkout isn't always a credit card; it's often Purchase Orders (POs) or Net-30/Net-60 terms.
**The Fix**: We need to wire up the payments microservice. More importantly, we should integrate the crm_adjust_net_terms AI endpoint we built earlier so the system can dynamically approve or reject a buyer's requested credit limit/net terms during checkout based on their payment history.
