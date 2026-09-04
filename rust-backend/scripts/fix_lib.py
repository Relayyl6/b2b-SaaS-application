with open('analytics/src/lib.rs', 'r', encoding='utf-8') as f:
    lib = f.read()

# Remove all occurrences
lines = lib.split('\n')
lines = [l for l in lines if l.strip() != 'pub mod events_pipeline;']

# Add back exactly once
lib = '\n'.join(lines) + '\npub mod events_pipeline;\n'

with open('analytics/src/lib.rs', 'w', encoding='utf-8') as f:
    f.write(lib)
