# SPEC-024: Colaboração em tempo real (ADR-010) — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] Spike da Fase 6 planejado.
- [ ] SPEC-021 e SPEC-023 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001, T-002 |
| FR-002 | T-003 |
| FR-003 | T-003 |
| FR-004 | T-004 |
| FR-005 | T-005 |
| FR-006 | T-006 |
| FR-007 | T-007 |
| FR-008 | T-008 |
| NFR-001 | T-002 |
| NFR-002 | T-006 |
| NFR-003 | T-003 |

## 3. Tarefas

### T-001 — Contrato AsyncAPI do canal
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** SPEC-021 T-001
**Checklist:**
- [ ] Contrato `contracts/events/collab.asyncapi.yaml`
- [ ] Mensagens de operação, presença, seleção e bloqueio
**AC:** Contrato validado e clientes gerados.
**Arquivos:** `contracts/events/collab.asyncapi.yaml`
**Verificação:** `./mvnw test`

### T-002 — Servidor: canal por documento e fan-out
**Requisito:** FR-001, NFR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-023 T-004, SPEC-021 T-002
**Checklist:**
- [ ] Autenticar e autorizar a conexão
- [ ] Distribuir operações com `server_seq`
- [ ] Benchmark de propagação
**AC:** A propagação cumpre p95 ≤ 300 ms.
**Arquivos:** `backend/collab/src/main/java/com/rabisco/platform/collab/channel/`
**Verificação:** `./mvnw test`

### T-003 — Presença, cursores e seleções efêmeros
**Requisito:** FR-002, FR-003, NFR-003
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-002
**Checklist:**
- [ ] Mensagens efêmeras fora do log
- [ ] Descarte ao desconectar
- [ ] Teste de ausência no log
**AC:** Nenhuma mensagem efêmera aparece no log.
**Arquivos:** `backend/collab/src/main/java/com/rabisco/platform/collab/presence/`
**Verificação:** `./mvnw test`

### T-004 — Autoria das alterações
**Requisito:** FR-004
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001, SPEC-021 T-001
**Checklist:**
- [ ] Usuário e dispositivo no envelope
- [ ] Consulta de autoria
**AC:** Cada operação mostra o autor.
**Arquivos:** `core/sync-engine/src/authorship.rs`
**Verificação:** `cargo test -p sync-engine`

### T-005 — Cliente: canal em tempo real e retomada
**Requisito:** FR-005
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-002, SPEC-021 T-006
**Checklist:**
- [ ] Reconexão com recuo exponencial
- [ ] Retomada pelo último `server_seq`
**AC:** Após queda, o cliente retoma sem perda nem duplicação.
**Arquivos:** `core/sync-engine/src/realtime.rs`
**Verificação:** `cargo test -p sync-engine`

### T-006 — Conflitos de propriedades, ordem e exclusão
**Requisito:** FR-006, NFR-002
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-005, SPEC-021 T-006
**Checklist:**
- [ ] Cenários multi-cliente: LWW, ordem fracionária, exclusão e ciclo
- [ ] Reconexões
**AC:** 100% dos cenários convergem.
**Arquivos:** `core/sync-engine/tests/collab_convergence.rs`
**Verificação:** `cargo test -p sync-engine`

### T-007 — Servidor: bloqueio cooperativo por camada raster
**Requisito:** FR-007
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-002
**Checklist:**
- [ ] Conceder um bloqueio por vez
- [ ] Expiração por inatividade
- [ ] Rejeitar traços de quem não detém
**AC:** Só o detentor grava traços na camada; o bloqueio expira por inatividade.
**Arquivos:** `backend/collab/src/main/java/com/rabisco/platform/collab/lock/`
**Verificação:** `./mvnw test`

### T-008 — Limite de editores simultâneos
**Requisito:** FR-008
**Prioridade:** Should | **Estimativa:** 2h
**Dependências:** T-002
**Checklist:**
- [ ] Limite configurável
- [ ] Degradar excedentes para leitura com aviso
**AC:** O excedente entra em modo leitura com aviso.
**Arquivos:** `backend/collab/src/main/java/com/rabisco/platform/collab/limit/`
**Verificação:** `./mvnw test`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-002)
T-004  (após T-001)
T-005  (após T-002)
T-006  (após T-005)
T-007  (após T-002)
T-008  (após T-002)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Concorrência raster antes do spike | T-007 | Bloqueio por camada |
| Latência entre regiões | T-002 | Região por workspace |
