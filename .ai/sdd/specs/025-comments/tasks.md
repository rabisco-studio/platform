# SPEC-025: Comentários e revisão — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] SPEC-023 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001 |
| FR-002 | T-002 |
| FR-003 | T-003 |
| FR-004 | T-001 |
| FR-005 | T-004 |
| NFR-001 | T-002 |

## 3. Tarefas

### T-001 — Modelo de comentários e contrato
**Requisito:** FR-001, FR-004
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** SPEC-023 T-004
**Checklist:**
- [ ] Entidade, fios e âncora
- [ ] Contrato `contracts/api/comments.yaml`
- [ ] Estado órfão
**AC:** Comentários são criados com âncora; nó excluído gera órfão.
**Arquivos:** `contracts/api/comments.yaml`
**Verificação:** `./mvnw test`

### T-002 — Fios, edição e resolução
**Requisito:** FR-002, NFR-001
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Respostas, editar e excluir o próprio
- [ ] Resolver e reabrir
- [ ] Benchmark de 500 comentários
**AC:** Só o autor edita; a listagem cumpre p95 ≤ 300 ms.
**Arquivos:** `backend/comments/src/main/java/com/rabisco/platform/comments/thread/`
**Verificação:** `./mvnw test`

### T-003 — Menções e notificações
**Requisito:** FR-003
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-002, SPEC-022 T-008
**Checklist:**
- [ ] Validar menção contra membros
- [ ] Notificar por e-mail e na interface
**AC:** Só membros são notificados.
**Arquivos:** `backend/comments/src/main/java/com/rabisco/platform/comments/mention/`
**Verificação:** `./mvnw test`

### T-004 — Entrega em tempo quase real
**Requisito:** FR-005
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-002, SPEC-024 T-002
**Checklist:**
- [ ] Publicar no canal da colaboração
- [ ] Alternativa por consulta periódica
**AC:** Novos comentários chegam aos conectados em segundos.
**Arquivos:** `backend/comments/src/main/java/com/rabisco/platform/comments/push/`
**Verificação:** `./mvnw test`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-002)
T-004  (após T-002)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Âncoras perdem sentido | T-001 | Estado órfão |
| Notificações em excesso | T-003 | Agrupamento |
