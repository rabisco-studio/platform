# SPEC-028: Interface responsiva entre dispositivos — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] SPEC-016 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001 |
| FR-002 | T-002 |
| FR-003 | T-003 |
| FR-004 | T-004 |
| FR-005 | T-005 |
| FR-006 | T-001 |
| NFR-001 | T-004 |

## 3. Tarefas

### T-001 — Tokens e faixas de largura
**Requisito:** FR-001, FR-006
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** SPEC-016 T-001
**Checklist:**
- [ ] Faixas compacto, médio e expandido
- [ ] Tokens de tamanho e espaçamento
**AC:** As três faixas são aplicadas por um único ponto de configuração.
**Arquivos:** `clients/shared/lib/tokens.dart`
**Verificação:** `flutter test`

### T-002 — Painéis adaptativos
**Requisito:** FR-002
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-016 T-003
**Checklist:**
- [ ] Coluna, gaveta e folha inferior
- [ ] Canvas com prioridade de espaço
**AC:** Nenhuma função some em largura compacta.
**Arquivos:** `clients/shared/lib/panels/`
**Verificação:** `flutter test`

### T-003 — Alvos de toque e áreas seguras
**Requisito:** FR-003
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Alvos de 44 pontos em modo de toque
- [ ] Áreas seguras
**AC:** Todos os controles em modo de toque têm alvo mínimo.
**Arquivos:** `clients/shared/lib/touch.dart`
**Verificação:** `flutter test`

### T-004 — Rotação, redimensionamento e janelas divididas
**Requisito:** FR-004, NFR-001
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-002
**Checklist:**
- [ ] Layout recalculado sem perder estado
- [ ] Benchmark de troca de layout
**AC:** A troca cumpre ≤ 100 ms e o estado permanece.
**Arquivos:** `clients/shared/lib/layout/`
**Verificação:** `flutter test`

### T-005 — Modos de entrada
**Requisito:** FR-005
**Prioridade:** Should | **Estimativa:** 2h
**Dependências:** T-001
**Checklist:**
- [ ] Detectar o último modo de entrada
- [ ] Indicadores de hover condicionais
**AC:** Os indicadores de hover só aparecem com ponteiro com hover.
**Arquivos:** `clients/shared/lib/input_mode.dart`
**Verificação:** `flutter test`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-001)
T-004  (após T-002)
T-005  (após T-001)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Divergência entre plataformas | T-001 | Tokens e testes visuais compartilhados |
