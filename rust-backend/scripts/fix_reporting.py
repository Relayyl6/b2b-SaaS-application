with open('analytics/src/reporting.rs', 'r') as f:
    rep = f.read()

rep = "use std::str::FromStr;\n" + rep

with open('analytics/src/reporting.rs', 'w') as f:
    f.write(rep)
