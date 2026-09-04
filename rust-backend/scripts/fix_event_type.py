import re

content = open('analytics/src/models.rs', encoding='utf-8').read()

# Add Display impl for EventType if not present
if 'impl std::fmt::Display for EventType' not in content:
    display_impl = """
impl std::fmt::Display for EventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EventType::Custom(s) => write!(f, "{}", s),
            other => write!(f, "{:?}", other),
        }
    }
}
"""
    # Insert after the EventType enum  
    m = re.search(r'(pub enum EventType.*?\n\})', content, re.DOTALL)
    if m:
        insert_pos = m.end()
        content = content[:insert_pos] + '\n' + display_impl + content[insert_pos:]
        open('analytics/src/models.rs', 'w', encoding='utf-8').write(content)
        print('Added Display impl for EventType')
    else:
        print('EventType enum not found')
else:
    print('Display impl already exists')

# Also check that EventType has #[derive(Debug)]
if '#[derive(Debug' not in content[content.index('pub enum EventType')-200:content.index('pub enum EventType')]:
    # Add derive above enum
    content = content.replace('pub enum EventType {', '#[derive(Debug, Clone, PartialEq)]\npub enum EventType {', 1)
    open('analytics/src/models.rs', 'w', encoding='utf-8').write(content)
    print('Added #[derive(Debug)] to EventType')
