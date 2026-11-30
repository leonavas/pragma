# usage: measure.py <dist_dir> [html_rel=index.html]
# JS gzip loaded on first load: <script src>, modulepreload, inline import(), then static imports recursively.
import re,sys,gzip,os
d=sys.argv[1]; html_rel=sys.argv[2] if len(sys.argv)>2 else 'index.html'
html=open(os.path.join(d,html_rel),encoding='utf8').read()
def resolve(base,ref):
    ref=ref.split('?')[0].split('#')[0]
    if ref.startswith('http'): return None
    p=os.path.join(d,ref.lstrip('/')) if ref.startswith('/') else os.path.normpath(os.path.join(os.path.dirname(base),ref))
    return p if os.path.isfile(p) and p.endswith(('.js','.mjs')) else None
seeds=set(re.findall(r'<script[^>]*\bsrc="([^"]+)"',html))
seeds|=set(re.findall(r'<link[^>]*rel="modulepreload"[^>]*href="([^"]+)"',html))
seeds|=set(re.findall(r'<link[^>]*href="([^"]+)"[^>]*rel="modulepreload"',html))
for s in re.findall(r'<script[^>]*>(.*?)</script>',html,re.S):
    seeds|=set(re.findall(r'import\(\s*["\']([^"\']+\.m?js)["\']',s))
    seeds|=set(re.findall(r'from\s*["\']([^"\']+\.m?js)["\']',s))
    seeds|=set(re.findall(r'["\'](/[^"\']+\.m?js)["\']',s))
seeds|=set(re.findall(r'component-url="([^"]+)"',html))|set(re.findall(r'renderer-url="([^"]+)"',html))
inline=sum(len(gzip.compress(s.encode(),9)) for s in re.findall(r'<script(?![^>]*\bsrc=)[^>]*>(.*?)</script>',html,re.S) if s.strip() and 'application/json' not in s)
base=os.path.join(d,html_rel); seen=set(); stack=[p for r in seeds if (p:=resolve(base,r))]
while stack:
    p=stack.pop()
    if p in seen: continue
    seen.add(p); src=open(p,encoding='utf8',errors='ignore').read()
    for r in re.findall(r'(?:import|export)\s*(?:[^"\'();]*?from\s*)?["\'](\.{1,2}/[^"\']+|/[^"\']+)["\']',src):
        q=resolve(p,r); q and stack.append(q)
tot=sum(len(gzip.compress(open(p,'rb').read(),9)) for p in seen)
print(f"{len(seen)} files {tot/1024:.1f} KB gzip (+ inline {inline/1024:.1f} KB)")
