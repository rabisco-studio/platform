# SPEC-036: Painéis personalizáveis — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] SPEC-016 e SPEC-028 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001 |
| FR-002 | T-002 |
| FR-003 | T-003 |
| FR-004 | T-004 |
| NFR-001 | T-001 |

## 3. Tarefas

### T-001 — Modelo de layout e acoplamento
**Requisito:** FR-001, NFR-001
**Prioridade:** Could | **Estimativa:** 4h
**Dependências:** SPEC-028 T-002
**Checklist:**
- [ ] Acoplar, flutuar, redimensionar e ocultar
- [ ] Benchmark de restauração
**AC:** O arranjo é restaurado em ≤ 200 ms.
**Arquivos:** `clients/shared/lib/dock/`
**Verificação:** `flutter test`

### T-002 — Espaços de trabalho
**Requisito:** FR-002
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Salvar, nomear, alternar e restaurar
**AC:** Alternar entre espaços reproduz o arranjo exato.
**Arquivos:** `clients/shared/lib/workspaces/`
**Verificação:** `flutter test`

### T-003 — Reatribuição de atalhos
**Requisito:** FR-003
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** SPEC-016 T-005
**Checklist:**
- [ ] Mapa editável
- [ ] Detecção de conflitos
**AC:** O conflito é avisado antes de confirmar.
**Arquivos:** `clients/shared/lib/shortcut_editor/`
**Verificação:** `flutter test`

### T-004 — Sincronização e exportação
**Requisito:** FR-004
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** T-002, T-003, SPEC-018 T-009
**Checklist:**
- [ ] Sincronizar pelas preferências
- [ ] Importar e exportar arranjos
**AC:** Layout e atalhos aparecem nos outros dispositivos.
**Arquivos:** `clients/shared/lib/prefs_sync/`
**Verificação:** `flutter test`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003
T-004  (após T-002, T-003)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Layout inválido em outra tela | T-001 | Ajuste automático e redefinição |
