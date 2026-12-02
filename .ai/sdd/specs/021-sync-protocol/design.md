# SPEC-021: Protocolo de sincronização (ADR-008, ADR-009) — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O cliente grava operações no log local e as envia em lotes idempotentes. O servidor autoriza, verifica blobs, atribui `server_seq` e distribui por cursor sem interpretar a carga. Os clientes reconciliam de modo determinístico segundo a ADR-009.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Servidor trata a carga como opaca; `server_seq` por documento | `sync` (backend) | TD-001 |
| FR-002 | Chave de idempotência por `op_id` com resposta determinística | `sync` (backend) | TD-002 |
| FR-003 | Cursor por dispositivo; paginação estável | `sync` (backend) | TD-003 |
| FR-004 | Fila no arquivo `.rbsc` (log local); transmissor em segundo plano | `sync-engine` | TD-004 |
| FR-005 | Aplicação em ordem de HLC com as regras LWW e de ciclo; vetores de convergência | `sync-engine`, `history-engine` | TD-005 |
| FR-006 | Verificação das referências de blobs com o módulo `blobs` | `sync` (backend) | TD-006 |
| FR-007 | `Authorizer` e verificação de sessão por lote | `sync` (backend) | TD-007 |
| FR-008 | Métricas OpenTelemetry no servidor e telemetria opt-in no cliente | `sync` (backend), `sync-engine` | TD-008 |
| FR-009 | Ponto de corte por instantâneo; operações antigas retidas pela política | `sync` (backend) | TD-009 |
| NFR-001 | Aplicação em lote e índices | `sync-engine` | — |
| NFR-002 | Transação única por lote | `sync` (backend) | — |
| NFR-003 | Conformance suite em duas linguagens | `sync-engine`, `sync` (backend) | — |

## 3. Arquitetura

```
sync-engine (cliente): fila local ──► push (lote idempotente) ──► servidor
servidor: autoriza ──► verifica blobs ──► server_seq ──► log
sync-engine: pull (cursor) ──► reconciliação determinística ──► history-engine/scene-engine
```

## 4. Modelo de dados

```rust
pub struct SyncCursor { pub document_id: Uuid, pub device_id: Uuid, pub since_seq: u64 }
pub struct PushResult { pub accepted: Vec<(OpId, u64)>, pub rejected: Vec<(OpId, SyncError)> }
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| Envelope de operação | `contracts/document-format/operation.json` | Possível: campos `blob_refs` e `server_seq`; exige Change Request. |
| API de sincronização | `contracts/api/sync.yaml` | Novo contrato OpenAPI para push e pull. |
| Vetores de convergência | `contracts/conformance/operations` | Ampliação com vetores de conflito (ADR-009). |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `sync-engine` | fila, push, pull, reconciliação | Novo (Fase 5) |
| `history-engine` | Aplicação de operações remotas | Alterado |

## 7. Compatibilidade e migração

O envelope tem `schema_version`; operações antigas continuam legíveis (SPEC-002 T-010).

## 8. Decisões técnicas

### TD-001 — Servidor opaco
A carga da operação é um blob JSON não interpretado.

### TD-002 — Idempotência
Resposta determinística por `op_id`.

### TD-003 — Cursor por dispositivo
Leitura paginada e estável.

### TD-004 — Fila local
Persistida no `.rbsc` antes de enviar.

### TD-005 — Reconciliação
Aplicação em ordem de HLC com as regras da ADR-009.

### TD-006 — Blobs antes das operações
O envelope declara as referências.

### TD-007 — Autorização por lote
Permissões e sessão verificadas.

### TD-008 — SLIs
Métricas padronizadas pela ADR-017.

### TD-009 — Compactação
Ponto de corte por instantâneo.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Envelope sem campos necessários | Change Request cedo |
| Convergência divergente entre linguagens | Vetores compartilhados |
