import json,os,re,glob,collections,hashlib
repo='/Users/humphrey/Project/Rust/floom/floom'
TMP='/tmp/floom-ec02-cargo-deny-0.22.3'
wsdirs={
 'root': repo,
 'ui': repo+'/crates/ecosystem/floom-ui',
 'editor': repo+'/crates/ecosystem/floom-editor',
 'plugins': repo+'/crates/ecosystem/plugins',
}
license_file_re=re.compile(r'(?i)^(license|licence|copying|copyright|notice|unlicense|patents|patent|third[-_]?party|legal)([._-].*)?$')
def source_type(p):
 s=p.get('source') or ''
 if s.startswith('registry+'): return 'registry'
 if s.startswith('git+'): return 'git'
 return 'path'
def rel_repo(path):
 try: return os.path.relpath(path,repo)
 except: return path

def scan_license_files(d):
 if not d or not os.path.isdir(d): return []
 out=[]
 for f in sorted(os.listdir(d)):
  fp=os.path.join(d,f)
  if os.path.isfile(fp) and license_file_re.match(f): out.append(f)
  elif os.path.isdir(fp) and f.upper() in ('LICENSES','LICENCE','LICENSES'):
   # one level inside LICENSES/
   for ff in sorted(os.listdir(fp)):
    if os.path.isfile(os.path.join(fp,ff)): out.append(os.path.relpath(os.path.join(fp,ff),d))
 return sorted(out)

def manifest_license_file(d):
 if not d: return None
 try: txt=open(os.path.join(d,'Cargo.toml'),errors='ignore').read()
 except: return None
 m=re.search(r'(?m)^\s*license[-_]file\s*=\s*"([^"]+)"',txt)
 return m.group(1) if m else None

# temp registry source dirs by crate name-version
regdirs=collections.defaultdict(list)
for reg in glob.glob(TMP+'/cargo-home/registry/src/*'):
 if not os.path.isdir(reg): continue
 for d in glob.glob(reg+'/*'):
  if os.path.isdir(d): regdirs[os.path.basename(d)].append(d)
# temp git checkout root
git_checkout=TMP+'/cargo-home/git/checkouts/winit-8836e04ddbb588c2/133268d'

# legal files at repo root & workspace roots
repo_root_files=scan_license_files(repo)
ws_root_files={ws:scan_license_files(wsdirs[ws]) for ws in wsdirs}

def find_pkg_dir(p):
 typ=source_type(p)
 if typ=='path': return os.path.dirname(p['manifest_path'])
 if typ=='registry':
  cands=regdirs.get(f"{p['name']}-{p['version']}",[])
  if not cands: return None
  # prefer index.crates.io, then rsproxy, then sorted
  cands=sorted(cands,key=lambda d:(0 if 'index.crates.io' in d else 1, d))
  return cands[0]
 if typ=='git':
  mp=p.get('manifest_path') or ''
  if mp.startswith(repo): return None
  # /Users/.../.cargo/git/checkouts/winit-<hash>/<rev>/<subpath>/Cargo.toml
  marker='/git/checkouts/'
  if marker in mp:
   tail=mp.split(marker,1)[1]
   cand=os.path.join(TMP,'cargo-home/git/checkouts',tail)
   if os.path.isfile(cand): return os.path.dirname(cand)
  # fallback based on manifest path components after rev
  parts=mp.split('/git/checkouts/')
  if len(parts)==2:
   rel=parts[1].split('/',2)
   if len(rel)>=3:
    sub=os.path.dirname(rel[2])
    cand=os.path.join(git_checkout,sub)
    if os.path.isfile(os.path.join(cand,'Cargo.toml')): return cand
 return None

# load metadata and lists
summary={}
packages_out={}
for ws in wsdirs:
 m=json.load(open(f'{repo}/docs/architecture-2.0/gap-21-d03/raw/{ws}-metadata.out'))
 meta_pkgs=m['packages']
 list_def=json.load(open(f'{TMP}/work/list-{ws}-default.json'))
 list_all=json.load(open(f'{TMP}/work/list-{ws}-all-features.json'))
 def parse_key(k):
  parts=k.split(' ',2); name,ver=parts[0],parts[1]; src=parts[2] if len(parts)>2 else ''
  if src.startswith('registry+'): typ='registry'
  elif src.startswith('git+'): typ='git'
  elif src.startswith('path+'): typ='path'
  else: typ='?'
  return name,ver,typ,src
 def match_keys(keys):
  # index metadata by n,v,typ and path normalized
  idx=collections.defaultdict(list)
  for p in meta_pkgs:
   idx[(p['name'],p['version'],source_type(p))].append(p)
  matched={}; unmatched=[]
  for k in keys:
   n,v,t,s=parse_key(k)
   cands=idx.get((n,v,t),[])
   if len(cands)==1: matched[k]=cands[0]
   elif len(cands)>1:
    if t=='path':
     path=s[len('path+'):].replace('file://','')
     # choose by dir equal or endswith
     chosen=None
     for p in cands:
      if os.path.dirname(p['manifest_path'])==path: chosen=p; break
     if not chosen:
      for p in cands:
       if os.path.dirname(p['manifest_path']).endswith(path) or path.endswith(os.path.dirname(p['manifest_path'])): chosen=p; break
     matched[k]=chosen or cands[0]
    else: matched[k]=cands[0]
   else: unmatched.append(k)
  return matched,unmatched
 def_map,def_un=match_keys(list_def.keys())
 all_map,all_un=match_keys(list_all.keys())
 def key_id(p): return (p['name'],p['version'],p.get('source') or '')
 def_map_ids={key_id(p) for p in def_map.values()}
 all_map_ids={key_id(p) for p in all_map.values()}
 entries=[]; id_to_entry={}
 # metadata packages
 for p in meta_pkgs:
  typ=source_type(p); d=find_pkg_dir(p)
  own_files=scan_license_files(d) if d else []
  lf_decl=p.get('license_file') or manifest_license_file(d)
  parent_files=[]
  if typ in ('path','git'):
   # repository root license file is contextual, not package-local
   if typ=='git':
    root=git_checkout
    parent_files=scan_license_files(root)
   else:
    parent_files=repo_root_files
  expr=p.get('license') or ''
  e={'name':p['name'],'version':p['version'],'source_type':typ,'source':p.get('source'),'in_metadata':True,
     'license_expression':expr,'license_file_declared':lf_decl,
     'package_dir':rel_repo(d) if d else None,
     'license_files_package_dir':own_files,
     'license_file_package_dir_present':bool(own_files),
     'repo_level_license_files':parent_files if typ in ('path','git') else [],
     'in_default_list_graph':key_id(p) in def_map_ids,
     'in_all_features_list_graph':key_id(p) in all_map_ids,
     'cargo_deny_list_licenses_default':list_def.get(next((k for k,p2 in def_map.items() if key_id(p2)==key_id(p)),''),{}).get('licenses') if key_id(p) in def_map_ids else None,
     }
  entries.append(e); id_to_entry[key_id(p)]=e
 # add extra root all-features package not in metadata
 for k in all_un:
   parts=k.split(' ',2); name,ver=parts[0],parts[1]; src=parts[2] if len(parts)>2 else ''
   path=src[len('path+'):].replace('file://','') if src.startswith('path+') else None
   d=path
   p2={'name':name,'version':ver}
   lf_decl=manifest_license_file(d)
   expr=None
   # parse manifest license field
   if d:
    txt=open(os.path.join(d,'Cargo.toml')).read()
    mm=re.search(r'(?m)^\s*license\s*=\s*"([^"]+)"',txt)
    expr=mm.group(1) if mm else None
   e={'name':p2['name'],'version':p2['version'],'source_type':'path','source':None,'in_metadata':False,
      'license_expression':expr,'license_file_declared':lf_decl,
      'package_dir':rel_repo(d) if d else None,
      'license_files_package_dir':scan_license_files(d),
      'license_file_package_dir_present':bool(scan_license_files(d)),
      'repo_level_license_files':repo_root_files,
      'in_default_list_graph':False,'in_all_features_list_graph':True,
      'cargo_deny_list_licenses_default':None}
   entries.append(e); id_to_entry[key_id(p2)]=e
 # summary aggregates
 meta_entries=[e for e in entries if e['in_metadata']]
 def expr_counter(entries, field='license_expression', only_key=None):
  c=collections.Counter()
  for e in entries:
   if only_key and not e[only_key]: continue
   c[e[field] or '']+=1
  return dict(c.most_common())
 def spdx_class(expr):
  if not expr: return 'MISSING'
  # no LicenseRef here; slash is invalid SPDX OR syntax; otherwise validate known tokens/operators
  if '/' in expr: return 'SPDX_INVALID'
  # simple token check against known standard IDs observed + operators/parens
  ids=re.findall(r'[A-Za-z0-9][A-Za-z0-9.+-]*',expr)
  ops={'OR','AND','WITH'}
  known={'0BSD','Apache-2.0','BSD-2-Clause','BSD-3-Clause','BSL-1.0','CC0-1.0','ISC','LGPL-2.1-or-later','MIT','MPL-2.0','Unicode-3.0','Unlicense','Zlib','LLVM-exception'}
  for i in ids:
   if i in ops: continue
   if i not in known: return 'SPDX_UNKNOWN'
  return 'SPDX_VALID'
 # expression class stats
 vc=collections.Counter(); pkg_cls=collections.Counter(); ids=set(); compound=collections.Counter(); slash=collections.defaultdict(list)
 for e in meta_entries:
  ex=e['license_expression'] or ''
  c=spdx_class(ex)
  pkg_cls[c]+=1
  if ex:
   ids.update(i for i in re.findall(r'[A-Za-z0-9][A-Za-z0-9.+-]*',ex) if i not in ('OR','AND','WITH'))
   if '/' in ex: slash[ex].append((e['name'],e['version'],e['source_type']))
   if ' AND ' in ex or '(' in ex: compound['AND_or_group']+=1
   if ' OR ' in ex or '/' in ex: compound['OR_or_slash']+=1
   if ' WITH ' in ex: compound['WITH']+=1
 # file stats
 file_stats=collections.Counter(); missing_by_type=collections.Counter(); missing_examples=collections.defaultdict(list)
 for e in meta_entries:
  if e['license_files_package_dir']:
   file_stats['package_local_present']+=1
  else:
   file_stats['package_local_missing']+=1
   missing_by_type[e['source_type']]+=1
   if len(missing_examples[e['source_type']])<8: missing_examples[e['source_type']].append(f"{e['name']} {e['version']}")
  if e['source_type'] in ('path','git') and not e['license_files_package_dir']:
   file_stats['path_or_git_no_local_with_repo_root']+=1 if e['repo_level_license_files'] else 0
  if e['license_file_declared']: file_stats['declared_license_file']+=1
 # list graph summaries
 def list_entries(flag): return [e for e in entries if e[flag]]
 for label, flag in [('default','in_default_list_graph'),('all','in_all_features_list_graph')]:
  sub=list_entries(flag)
  cnt=len(sub) if ws!='root' or label=='default' else None
  # fallback use raw list count
  rawcnt=len(list_def if label=='default' else list_all)
  cls=collections.Counter(spdx_class(e['license_expression']) for e in sub)
  summary.setdefault(ws,{})[f'list_{label}']={
    'package_count_raw':rawcnt,'matched_metadata_count':len(sub),
    'unmatched_keys':def_un if label=='default' else all_un,
    'source_counts':dict(collections.Counter(e['source_type'] for e in sub)),
    'unique_expression_count':len(set(e['license_expression'] for e in sub)),
    'expression_counts':expr_counter(sub),
    'spdx_package_classes':dict(cls),
    'package_local_license_file_present':sum(1 for e in sub if e['license_files_package_dir']),
    'package_local_license_file_missing':sum(1 for e in sub if not e['license_files_package_dir']),
  }
 summary[ws].update({
  'workspace_manifest':f'{rel_repo(wsdirs[ws])}/Cargo.toml'.replace('/Cargo.toml','/Cargo.toml'),
  'workspace_dir':rel_repo(wsdirs[ws]),
  'workspace_root_license_files':ws_root_files[ws],
  'metadata_package_count':len(meta_pkgs),
  'workspace_member_count':len(m['workspace_members']),
  'unique_expression_count':len(set(e['license_expression'] for e in meta_entries)),
  'expression_counts':expr_counter(meta_entries),
  'spdx_package_classes':dict(pkg_cls),
  'spdx_unique_expression_classes':dict(collections.Counter(spdx_class(ex) for ex in set(e['license_expression'] for e in meta_entries))),
  'license_ids_seen':sorted(ids),
  'slash_expressions':{k:v for k,v in slash.items()},
  'compound_package_counts':dict(compound),
  'license_file_stats':dict(file_stats),
  'package_local_missing_by_source':dict(missing_by_type),
  'package_local_missing_examples':dict(missing_examples),
  'source_counts':dict(collections.Counter(e['source_type'] for e in meta_entries)),
  'all_features_added':sorted(set(e['name']+' '+e['version'] for e in list_entries('in_all_features_list_graph'))-set(e['name']+' '+e['version'] for e in list_entries('in_default_list_graph'))),
  'all_features_removed':sorted(set(e['name']+' '+e['version'] for e in list_entries('in_default_list_graph'))-set(e['name']+' '+e['version'] for e in list_entries('in_all_features_list_graph'))),
 })
 # extra package info
 extra=[e for e in entries if e['name']=='floom-winit-ohos']
 summary[ws]['extra_all_features_entries']=extra
 packages_out[ws]=entries
 print('\n===',ws,'===')
 s=summary[ws]
 print('metadata',s['metadata_package_count'],'members',s['workspace_member_count'],'unique expr',s['unique_expression_count'],'classes',s['spdx_package_classes'])
 print('unique expr classes',s['spdx_unique_expression_classes'])
 print('source',s['source_counts'])
 print('license file stats',s['license_file_stats'],'missing_by_source',s['package_local_missing_by_source'],'examples',s['package_local_missing_examples'])
 print('default',s['list_default']['package_count_raw'],s['list_default']['source_counts'],'unique',s['list_default']['unique_expression_count'],s['list_default']['spdx_package_classes'],'file',s['list_default']['package_local_license_file_present'],s['list_default']['package_local_license_file_missing'])
 print('all',s['list_all']['package_count_raw'],s['list_all']['source_counts'],'unique',s['list_all']['unique_expression_count'],s['list_all']['spdx_package_classes'],'added',s['all_features_added'],'removed',s['all_features_removed'])
 print('slash',s['slash_expressions'])
 print('rootfiles',s['workspace_root_license_files'],'extra',[(e['name'],e['version'],e['license_expression'],e['license_files_package_dir']) for e in s['extra_all_features_entries']])

json.dump(summary,open('/tmp/ec02-summary.json','w'),indent=2,sort_keys=True)
json.dump(packages_out,open('/tmp/ec02-packages.json','w'),indent=2,sort_keys=True)
print('\nwritten /tmp/ec02-summary.json /tmp/ec02-packages.json')
