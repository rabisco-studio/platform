# SPEC-026: iPadOS e Android; gestos multitouch — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] DEC-004 decidida (tablet de referência).
- [ ] SPEC-016 e SPEC-028 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001 |
| FR-002 | T-003 |
| FR-003 | T-002 |
| FR-004 | T-002 |
| FR-005 | T-004 |
| FR-006 | T-005 |
| NFR-001 | T-002 |
| NFR-002 | T-004 |

## 3. Tarefas

### T-001 — Empacotamento para iPadOS e Android
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** SPEC-016 T-010
**Checklist:**
- [ ] Builds assinados no CI
- [ ] Smartphones em melhor esforço
**AC:** Builds verdes para os dois sistemas.
**Arquivos:** `clients/mobile/README.md`
**Verificação:** `flutter build apk`

### T-002 — Entrada de caneta e palm rejection
**Requisito:** FR-003, FR-004, NFR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-016 T-002
**Checklist:**
- [ ] Campos de pressão, inclinação, rotação e hover
- [ ] Rejeição da palma
- [ ] Ações da caneta como atalhos
- [ ] Benchmark de latência
**AC:** A interface adiciona ≤ 8 ms; a palma não deixa marcas.
**Arquivos:** `clients/mobile/lib/input/pen.dart`
**Verificação:** `flutter test`

### T-003 — Gestos multitouch
**Requisito:** FR-002
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-002
**Checklist:**
- [ ] Pinça, mover e girar com dois dedos
- [ ] Dois e três dedos para desfazer e refazer
- [ ] Gestos cedem ao traço de caneta
**AC:** Os gestos funcionam e não interrompem um traço.
**Arquivos:** `clients/mobile/lib/gestures/`
**Verificação:** `flutter test`

### T-004 — Ciclo de vida e pressão de memória
**Requisito:** FR-005, NFR-002
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-002 T-007, SPEC-006 T-009
**Checklist:**
- [ ] `flush_pending` ao pausar
- [ ] `on_memory_pressure` ao sinal do sistema
- [ ] Teste com R-A no orçamento do tablet
**AC:** Nenhum dado é perdido; a memória respeita o orçamento do tablet.
**Arquivos:** `clients/mobile/lib/lifecycle/`
**Verificação:** `flutter test`

### T-005 — Integração com arquivos e compartilhamento
**Requisito:** FR-006
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Seletor de documentos e folha de compartilhamento
- [ ] Abrir com
**AC:** É possível importar e exportar pelos recursos do sistema.
**Arquivos:** `clients/mobile/lib/files/`
**Verificação:** `flutter test`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-002)
T-004  (após T-001)
T-005  (após T-001)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Latência da caneta no Android | T-002 | Aparelhos de referência |
| Memória do tablet | T-004 | Orçamento por plataforma |
