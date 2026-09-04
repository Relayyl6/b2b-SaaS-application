import re

with open('analytics/src/handlers/mod.rs', 'r') as f:
    content = f.read()

content = content.replace('JobError::Fatal(', 'std::io::Error::new(std::io::ErrorKind::Other, ')
content = content.replace('JobError::Retryable(', 'std::io::Error::new(std::io::ErrorKind::Other, ')

with open('analytics/src/handlers/mod.rs', 'w') as f:
    f.write(content)
