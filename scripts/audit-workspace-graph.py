#!/usr/bin/env python3
"""Write a source-backed graph of workspace crates, edges and layer crossings."""
import argparse
import json
import subprocess
from collections import defaultdict
from datetime import datetime, timezone
from pathlib import Path

LAYERS = {
    'floom-types': 0,
    'floom-core': 1,
    'floom-runtime-core': 2, 'floom-signal': 2,
    'floom-layout': 3, 'floom-style': 3, 'floom-text': 3, 'floom-scene': 3,
    'floom-virtual': 3, 'floom-accessibility': 3,
    'floom-renderer': 4, 'floom-renderer-software': 4, 'floom-renderer-vello': 4,
    'floom-renderer-tui': 4, 'floom-renderer-web': 4,
    'floom-platform': 4, 'floom-platform-desktop': 4, 'floom-platform-android': 4,
    'floom-platform-web': 4, 'floom-platform-tui': 4, 'floom-platform-embedded': 4,
    'floom-platform-ios': 4, 'floom-platform-harmony': 4,
    'floom-native': 4, 'floom-native-ffi': 4, 'floom-ui-events-winit': 4,
    'floom-plugin-webview': 5, 'floom-plugin-camera': 5, 'floom-plugin-battery': 5,
    'floom-plugin-connectivity': 5, 'floom-plugin-device-info': 5,
    'floom-plugin-local-auth': 5, 'floom-plugin-location': 5, 'floom-plugin-notifications': 5,
    'floom-plugin-sensors': 5, 'floom-plugin-share': 5, 'floom-plugin-vibration': 5,
    'floom-plugin-package-info': 5, 'floom-plugin-paths': 5, 'floom-plugin-open-url': 5,
    'floom-plugin-file-dialog': 5, 'floom-plugin-prefs': 5, 'floom-plugin-wakelock': 5,
    'floom-plugin-network-info': 5, 'floom-plugin-background-work': 5, 'floom-plugin-mdns': 5,
    'floom-plugin-secure-storage': 5, 'floom-plugin-tray': 5,
    'floom-animation': 5, 'floom-focus': 5, 'floom-persistence': 5,
    'floom-widgets': 6, 'floom-widgets-data': 6,
    'floom-app': 7,
    'floom-testkit': 8, 'floom-snapshot': 8, 'floom-dsl': 8, 'floom-hot-reload': 8,
    'floom-inspector': 8, 'floom-devtools': 8, 'floom-accuracy': 8, 'floom-tsx': 8,
    'floom': 9, 'floom-cli': 9, 'floom-mcp': 9,
}
MANIFESTS = (
    ('root', 'Cargo.toml'),
    ('plugins', 'crates/ecosystem/plugins/Cargo.toml'),
    ('floom-ui', 'crates/ecosystem/floom-ui/Cargo.toml'),
    ('floom-editor', 'crates/ecosystem/floom-editor/Cargo.toml'),
)
ALLOWLIST = [{
    'kind': 'facade', 'crate': 'floom',
    'reason': 'public facade aggregates platform, GPU, renderer and tooling tiers by design',
}]


def sccs(nodes, adj):
    index = 0
    stack, on_stack, idx, low, out = [], set(), {}, {}, []

    def visit(v):
        nonlocal index
        idx[v] = low[v] = index
        index += 1
        stack.append(v)
        on_stack.add(v)
        for w in adj.get(v, ()):
            if w not in idx:
                visit(w)
                low[v] = min(low[v], low[w])
            elif w in on_stack:
                low[v] = min(low[v], idx[w])
        if low[v] == idx[v]:
            comp = []
            while True:
                w = stack.pop()
                on_stack.discard(w)
                comp.append(w)
                if w == v:
                    break
            if len(comp) > 1:
                out.append(sorted(comp))

    for node in sorted(nodes):
        if node not in idx:
            visit(node)
    return sorted(out, key=lambda c: c[0])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--root', type=Path, default=Path(__file__).resolve().parents[1])
    ap.add_argument('--output', type=Path, default=None)
    ap.add_argument('--date', default=datetime.now(timezone.utc).date().isoformat())
    args = ap.parse_args()
    root = args.root.resolve()
    output = args.output or root / 'docs/audits/2026-12-workspace-graph.json'
    head = subprocess.check_output(['git', '-C', str(root), 'rev-parse', '--short', 'HEAD'], text=True).strip()
    branch = subprocess.check_output(['git', '-C', str(root), 'rev-parse', '--abbrev-ref', 'HEAD'], text=True).strip()

    workspaces, all_crates, edges, inventory = [], [], [], []
    for ws_name, manifest in MANIFESTS:
        meta = json.loads(subprocess.check_output([
            'cargo', 'metadata', '--format-version', '1', '--no-deps',
            '--manifest-path', str(root / manifest),
        ], cwd=root, stderr=subprocess.DEVNULL))
        ids = set(meta['workspace_members'])
        pkgs = [p for p in meta['packages'] if p['id'] in ids]
        names = {p['name'] for p in pkgs}
        nodes, local_edges = [], []
        for pkg in pkgs:
            md = Path(pkg['manifest_path']).parent
            rel = md.relative_to(root).as_posix() if md.is_relative_to(root) else md.as_posix()
            deps = []
            for dep in pkg['dependencies']:
                if dep['name'] not in names:
                    continue
                edge = {
                    'from': pkg['name'], 'to': dep['name'], 'workspace': ws_name,
                    'kind': dep.get('kind') or 'normal',
                    'optional': bool(dep.get('optional')),
                    'features': dep.get('features', []), 'target': dep.get('target'),
                }
                deps.append(edge)
                local_edges.append(edge)
                edges.append(edge)
            rs = list(md.rglob('*.rs')) if md.exists() else []
            src = [f for f in rs if '/src/' in f.as_posix() and '/target/' not in f.as_posix()]
            tests = [f for f in rs if '/tests/' in f.as_posix()]
            lines = sum(len(f.read_text(errors='ignore').splitlines()) for f in src)
            node = {
                'name': pkg['name'], 'workspace': ws_name,
                'manifest': Path(pkg['manifest_path']).relative_to(root).as_posix(), 'dir': rel,
                'version': pkg['version'], 'layer': LAYERS.get(pkg['name']),
                'features': pkg.get('features', {}),
                'targets': [{
                    'name': t['name'], 'kind': list(t['kind']),
                    'crate_types': t.get('crate_types', []),
                } for t in pkg.get('targets', [])],
                'dependencies': deps,
            }
            nodes.append(node)
            all_crates.append(node)
            inventory.append({
                'crate': pkg['name'], 'workspace': ws_name,
                'rust_source_files': len(src), 'rust_test_files': len(tests),
                'rust_source_lines': lines,
            })
        adj_all, adj_ship, indeg, outdeg = (defaultdict(list), defaultdict(list),
                                            defaultdict(int), defaultdict(int))
        for e in local_edges:
            adj_all[e['from']].append(e['to'])
            outdeg[e['from']] += 1
            indeg[e['to']] += 1
            if e['kind'] != 'dev':
                adj_ship[e['from']].append(e['to'])
        workspaces.append({
            'name': ws_name, 'manifest': manifest, 'member_count': len(pkgs),
            'members': sorted(names), 'crates': nodes,
            'metrics': {
                'indegree': dict(sorted(indeg.items())),
                'outdegree': dict(sorted(outdeg.items())),
                'sccs_shipped': sccs(names, adj_ship), 'sccs_all': sccs(names, adj_all),
            },
        })

    cross, upward = [], []
    for e in edges:
        a, b = LAYERS.get(e['from']), LAYERS.get(e['to'])
        if a is None or b is None or e['kind'] == 'dev':
            continue
        row = {
            'from': e['from'], 'from_layer': a, 'to': e['to'], 'to_layer': b,
            'workspace': e['workspace'], 'kind': e['kind'],
        }
        cross.append(row)
        if b > a:
            upward.append(row)
    layer_counts = defaultdict(int)
    for crate in all_crates:
        if crate['layer'] is not None:
            layer_counts[str(crate['layer'])] += 1
    graph = {
        'schema': 'floom-workspace-graph-v1',
        'repository': 'https://github.com/ShuttleSpace/floom',
        'branch': branch, 'head': head, 'date': args.date,
        'generated_with': 'scripts/audit-workspace-graph.py (cargo metadata --format-version 1 --no-deps)',
        'workspaces': workspaces,
        'crates': [{k: v for k, v in c.items() if k != 'dependencies'} for c in all_crates],
        'edges': edges,
        'architecture': {
            'layers': LAYERS,
            'layer_counts': dict(sorted(layer_counts.items(), key=lambda x: int(x[0]))),
            'cross_layer_edges': cross, 'upward_shipped_edges': upward,
            'allowlist': ALLOWLIST,
            'note': 'Satellite design-system/editor crates are outside the root layer table; plugins are L5; floom-cli/floom-mcp are L9.',
        },
        'source_inventory': inventory,
        'summary': {
            'workspaces': len(workspaces), 'packages': len(all_crates),
            'edges': len(edges), 'shipped_cross_layer_edges': len(cross),
            'upward_shipped_edges': len(upward),
        },
    }
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(graph, indent=2, ensure_ascii=False) + '\n')
    print(json.dumps(graph['summary'], indent=2))


if __name__ == '__main__':
    main()
