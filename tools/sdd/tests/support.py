"""Caminhos e utilitários comuns dos testes de tools/sdd (só biblioteca padrão)."""
import pathlib
import shutil
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
if str(ROOT / 'tools' / 'sdd') not in sys.path:
    sys.path.insert(0, str(ROOT / 'tools' / 'sdd'))


def copy_repo():
    """Cópia do repositório (sem .git) em diretório temporário. Devolve (TemporaryDirectory, Path)."""
    tmp = tempfile.TemporaryDirectory()
    dst = pathlib.Path(tmp.name) / 'repo'
    shutil.copytree(ROOT, dst, ignore=shutil.ignore_patterns('.git', '__pycache__', '_site'))
    _close_open_questions(dst)
    return tmp, dst


def _close_open_questions(root):
    """Perguntas abertas (Q-nnn (aberta)) são avisos legítimos no repositório real e falhariam o --strict
    destes testes, que verificam outra coisa. Na cópia, elas são marcadas como respondidas."""
    for req in (pathlib.Path(root) / '.ai/sdd/specs').glob('*/requirements.md'):
        text = req.read_text(encoding='utf-8')
        if '(aberta)' in text:
            req.write_text(text.replace('(aberta)', '(respondida)'), encoding='utf-8', newline='')


def _csv(value):
    return '"' + value + '"' if ',' in value else value


def _append_line(path, line):
    text = path.read_text(encoding='utf-8')
    nl = '\r\n' if '\r\n' in text else '\n'
    if not text.endswith('\n'):
        text += nl
    path.write_text(text + line + nl, encoding='utf-8', newline='')


def plan_spec(root, nnn, slug, titulo, area, fase, release, rigor, req_ids=()):
    """Acrescenta à cópia uma spec sintética "planejada" (com requisitos opcionais) e regenera os derivados.
    Os testes de new_spec não dependem de o repositório real ainda ter specs por escrever."""
    root = pathlib.Path(root)
    _append_line(root / 'docs/requirements/spec-catalog.csv', f'{nnn},{slug},{_csv(titulo)},{area},{fase},{release},{rigor},planejada')
    for rid in req_ids:
        _append_line(root / 'docs/requirements/requirements-catalog.csv',
                     f'{rid},RF,Teste,Requisito de teste,Must,{release},SPEC-{nnn},,teste')
    summary = root / '.ai/sdd/specs/spec-summary.md'
    text = summary.read_text(encoding='utf-8')
    nl = '\r\n' if '\r\n' in text else '\n'
    lines = text.split(nl)
    last = max(i for i, ln in enumerate(lines) if ln.startswith('| SPEC-'))
    lines.insert(last + 1, f'| SPEC-{nnn} | {titulo} | — |')
    summary.write_text(nl.join(lines), encoding='utf-8', newline='')
    subprocess.run([sys.executable, str(root / 'tools/sdd/generate.py')], cwd=str(root), check=True,
                   capture_output=True, text=True, encoding='utf-8')


def write(root, rel, text):
    p = pathlib.Path(root) / rel
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(text, encoding='utf-8', newline='\n')
