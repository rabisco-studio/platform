# SPEC-021: Protocolo de sincronização (ADR-008, ADR-009) — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] Q-001 respondida pelo PO em 2026-12-02; Change Request do envelope aberta.
- [ ] SPEC-003, SPEC-019 e SPEC-020 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001, T-002 |
| FR-002 | T-002 |
| FR-003 | T-003 |
| FR-004 | T-005 |
| FR-005 | T-006 |
| FR-006 | T-004 |
| FR-007 | T-004 |
| FR-008 | T-008 |
| FR-009 | T-009 |
| NFR-001 | T-006 |
| NFR-002 | T-002 |
| NFR-003 | T-007 |

## 3. Tarefas

### T-001 — Contrato de sincronização e extensão do envelope
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** SPEC-003 T-006, SPEC-019 T-001
**Checklist:**
- [ ] Contrato `contracts/api/sync.yaml`
- [ ] Change Request do envelope, se necessária
**AC:** Contrato validado; envelope com os campos aprovados.
**Arquivos:** `contracts/api/sync.yaml`
**Verificação:** `./mvnw test`

### T-002 — Servidor: ordenação e envio idempotente
**Requisito:** FR-001, FR-002, NFR-002
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] `server_seq` por documento
- [ ] Idempotência por `op_id`
- [ ] Benchmark de lote de 100
**AC:** Reenvio não duplica; o lote cumpre p95 ≤ 500 ms.
**Arquivos:** `backend/sync/src/main/java/com/rabisco/platform/sync/push/`
**Verificação:** `./mvnw test`

### T-003 — Servidor: leitura por cursor
**Requisito:** FR-003
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-002
**Checklist:**
- [ ] Cursor por dispositivo
- [ ] Paginação estável
**AC:** O cliente lê todas as operações sem repetição nem lacuna.
**Arquivos:** `backend/sync/src/main/java/com/rabisco/platform/sync/pull/`
**Verificação:** `./mvnw test`

### T-004 — Servidor: referências de blobs e autorização
**Requisito:** FR-006, FR-007
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-002, SPEC-020 T-003, SPEC-018 T-010
**Checklist:**
- [ ] Verificar blobs declarados
- [ ] Autorizar lote e rejeitar dispositivo revogado
**AC:** Lotes com blob ausente ou sem permissão são rejeitados.
**Arquivos:** `backend/sync/src/main/java/com/rabisco/platform/sync/guard/`
**Verificação:** `./mvnw test`

### T-005 — Cliente: fila local persistente e transmissor
**Requisito:** FR-004
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-002 T-004
**Checklist:**
- [ ] Fila no `.rbsc`
- [ ] Recuo exponencial e retomada após reinício
**AC:** Operações offline são enviadas ao reconectar sem duplicação nem perda.
**Arquivos:** `core/sync-engine/src/queue.rs`
**Verificação:** `cargo test -p sync-engine`

### T-006 — Cliente: reconciliação determinística
**Requisito:** FR-005, NFR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-005, SPEC-003 T-009
**Checklist:**
- [ ] Ordem de HLC e regras da ADR-009
- [ ] Benchmark de 1.000 operações
**AC:** A reconciliação cumpre ≤ 10 s e converge nos vetores de teste.
**Arquivos:** `core/sync-engine/src/reconcile.rs`
**Verificação:** `cargo test -p sync-engine`

### T-007 — Conformance de convergência em Rust e Java
**Requisito:** NFR-003
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-006, T-004
**Checklist:**
- [ ] Vetores de conflito em `contracts/conformance/operations`
- [ ] Execução nas duas linguagens
**AC:** 100% dos vetores passam em Rust e em Java.
**Arquivos:** `contracts/conformance/operations`
**Verificação:** `cargo test -p sync-engine`

### T-008 — SLIs de sincronização
**Requisito:** FR-008
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-002, T-003, T-005, SPEC-022 T-006
**Checklist:**
- [ ] Métricas no servidor
- [ ] Telemetria opt-in no cliente
**AC:** Os cinco SLIs da ADR-017 são emitidos.
**Arquivos:** `backend/sync/src/main/java/com/rabisco/platform/sync/metrics/`
**Verificação:** `./mvnw test`

### T-009 — Compactação do log por instantâneo
**Requisito:** FR-009
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-003, SPEC-019 T-004
**Checklist:**
- [ ] Ponto de corte por instantâneo
- [ ] Teste de reconstrução
**AC:** O documento é reconstruído após a compactação.
**Arquivos:** `backend/sync/src/main/java/com/rabisco/platform/sync/compaction/`
**Verificação:** `./mvnw test`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-002)
T-004  (após T-002)
T-005  (após T-001)
T-006  (após T-005)
T-007  (após T-006, T-004)
T-008  (após T-002, T-003, T-005)
T-009  (após T-003)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Envelope sem campos | T-001 | Change Request cedo |
| Divergência Rust e Java | T-007 | Vetores comuns |
