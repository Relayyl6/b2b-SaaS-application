with open('analytics/src/generated_routes.rs', 'r') as f:
    routes = f.read()

routes = "use crate::handlers::orders_get_history;\n" + routes

with open('analytics/src/generated_routes.rs', 'w') as f:
    f.write(routes)
