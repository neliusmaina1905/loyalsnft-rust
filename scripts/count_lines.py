from pathlib import Path
skip={'.git','target','.cargo-home','__MACOSX'}
root=Path(__file__).resolve().parents[1]
counts={}
for p in root.rglob('*'):
    if not p.is_file() or any(part in skip for part in p.parts):
        continue
    try:
        data=p.read_bytes()
        if b'\0' in data[:4096]:
            continue
        text=data.decode('utf-8')
    except Exception:
        continue
    ext=p.suffix.lower() or '[noext]'
    counts[ext]=counts.get(ext,0)+text.count('\n')+(0 if text.endswith('\n') else 1)
for ext,n in sorted(counts.items(), key=lambda kv:-kv[1]):
    print(f'{ext:12} {n:8}')
print('TOTAL       ', sum(counts.values()))
