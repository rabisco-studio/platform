# SPEC-037: Acessibilidade e internacionalização — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] Q-001 respondida pelo PO em 2026-12-02.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001 |
| FR-002 | T-002 |
| FR-003 | T-003 |
| FR-004 | T-004 |
| FR-005 | T-004 |
| FR-006 | T-005 |
| NFR-001 | T-001 |
| NFR-002 | T-003 |

## 3. Tarefas

### T-001 — Semântica e lista navegável de camadas
**Requisito:** FR-001, NFR-001
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** SPEC-016 T-003
**Checklist:**
- [ ] Rótulos, papéis e estados
- [ ] Lista de camadas e propriedades como alternativa ao canvas
- [ ] Roteiro de testes com leitor de tela
**AC:** Os fluxos principais são completáveis com leitor de tela.
**Arquivos:** `clients/shared/lib/a11y/`
**Verificação:** `flutter test`

### T-002 — Alto contraste, escala de texto e movimento reduzido
**Requisito:** FR-002
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** SPEC-016 T-007
**Checklist:**
- [ ] Tema de alto contraste
- [ ] Escala de texto
- [ ] Redução de movimento
- [ ] Indicadores além da cor
**AC:** As opções funcionam e persistem.
**Arquivos:** `clients/shared/lib/a11y/tokens.dart`
**Verificação:** `flutter test`

### T-003 — Externalizar textos e trocar idioma
**Requisito:** FR-003, NFR-002
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** Nenhuma
**Checklist:**
- [ ] Catálogos de mensagens
- [ ] Troca de idioma sem reiniciar
- [ ] Lint de cadeias fixas
**AC:** Nenhum texto fixo no código; a troca é imediata.
**Arquivos:** `clients/shared/lib/l10n/`
**Verificação:** `flutter test`

### T-004 — Convenções regionais e unidades
**Requisito:** FR-004, FR-005
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** T-003, SPEC-001 T-004
**Checklist:**
- [ ] Datas, números e moeda
- [ ] Unidades px, mm, cm, in e pt com conversão por DPI
**AC:** As conversões coincidem com os valores esperados.
**Arquivos:** `clients/shared/lib/units/`
**Verificação:** `flutter test`

### T-005 — Escritas bidirecionais e fontes internacionais
**Requisito:** FR-006
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** T-003
**Checklist:**
- [ ] Layout da direita para a esquerda
- [ ] Fontes de reserva
**AC:** A interface em árabe ou hebraico é espelhada corretamente.
**Arquivos:** `clients/shared/lib/bidi/`
**Verificação:** `flutter test`

## 4. Ordem de execução

```
T-001
T-002
T-003
T-004  (após T-003)
T-005  (após T-003)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Idiomas indefinidos | T-003 | Q-001 |
| Escritas complexas | T-005 | Testes representativos |
