"""Read-only frozen source/assets fence helpers."""
import hashlib,json
from pathlib import Path

def sha(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream,"sha256").hexdigest()

def source_snapshot(root):
    paths = [root / p for p in ('Cargo.toml', 'Cargo.lock', 'assets/models/motion.json',
                               'docs/third_party/ASSETS.csv', 'tools/run_racer_ai_checks.py')]
    paths += [p for parent in ('src', 'crates', 'vendor') for p in (root / parent).rglob('*')
              if p.is_file() and (p.suffix in ('.rs', '.json', '.wesl', '.wgsl') or p.name == 'Cargo.toml')]
    paths += [p for p in (root / 'content').rglob('*') if p.is_file()]
    files = {str(p.relative_to(root)): sha(p) for p in sorted(set(paths))}
    return files, hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest()

def asset_snapshot(root):
    # Follow frozen asset directory links and retain both logical identity and
    # resolved path. Cycle detection is ancestry-local, not a skipped alias.
    files = {}
    def visit(path, ancestry):
        actual = path.resolve(strict=True)
        if path.is_dir():
            if actual in ancestry:
                raise ValueError('asset symlink cycle: ' + str(path))
            for child in sorted(path.iterdir()):
                visit(child, ancestry | {actual})
        elif path.is_file():
            files[str(path.relative_to(root))] = {'resolved': str(actual), 'sha256': sha(path), 'bytes': path.stat().st_size}
        else:
            raise ValueError('unsupported asset path: ' + str(path))
    for parent in ('assets', 'art'):
        visit(root / parent, set())
    return files, hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest()

