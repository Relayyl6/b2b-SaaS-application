import re
text = open('step_291.txt', encoding='utf-8').read()
code = text.split('## 1. Enhanced Recommendations Service')[1].split('`ust')[1].split('`')[0]
open(r'analytics\src\recommendations.rs', 'w', encoding='utf-8').write(code.strip())
