import re
p = 'README.md'
L = open(p, encoding='utf-8').read().split('\n')
out = []
i = 0
while i < len(L):
    l = L[i]
    if l.startswith('| Function | Returns or writes'):
        i += 2
        while i < len(L) and L[i].startswith('|'):
            c = [x.strip() for x in re.split(r'(?<!\\)\|', L[i])[1:-1]]
            name, ret, inp, note = c
            m = re.match(r'\[(`\w+`)\]\((#\w+)\)', name)
            s = f'- [{m.group(1)}]({m.group(2)}): returns {ret}'
            if inp:
                s += f'; inputs {inp}'
            s += '.'
            if note and note != '-':
                s += ' ' + note
            out.append(s)
            i += 1
        continue
    out.append(l)
    i += 1
t = '\n'.join(out)


def sig(m):
    s = m.group(0)
    if len(s) <= 72:
        return s
    h, rest = s.split('(', 1)
    args, tail = rest.rsplit(')', 1)
    parts = [a.strip() for a in args.split(', ')]
    return h + '(\n' + ''.join(f'    {a},\n' for a in parts) + ')' + tail


t = re.sub(r'^pub fn .*$', sig, t, flags=re.M)
t = t.replace('    Err(Error::InvalidInput { name, reason }) => println!("bad input {name}: {reason}"),',
              '    Err(Error::InvalidInput { name, reason }) => {\n        println!("bad input {name}: {reason}")\n    }')
t = t.replace('let (mut num, mut den, mut work) = ([0.0_f64; 3], [0.0_f64; 3], [0.0_f64; 6]);',
              'let (mut num, mut den, mut work) =\n    ([0.0_f64; 3], [0.0_f64; 3], [0.0_f64; 6]);')
open(p, 'w', encoding='utf-8').write(t)
d = 'tests/doc_examples.rs'
s = open(d, encoding='utf-8').read()
s = s.replace('        Err(Error::InvalidInput { name, reason }) => println!("bad input {name}: {reason}"),',
              '        Err(Error::InvalidInput { name, reason }) => {\n            println!("bad input {name}: {reason}")\n        }')
s = s.replace('    let (mut num, mut den, mut work) = ([0.0_f64; 3], [0.0_f64; 3], [0.0_f64; 6]);',
              '    let (mut num, mut den, mut work) =\n        ([0.0_f64; 3], [0.0_f64; 3], [0.0_f64; 6]);')
open(d, 'w', encoding='utf-8').write(s)
