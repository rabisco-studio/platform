# SPEC-024: Colaboração em tempo real (ADR-010) — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O backend mantém um canal WebSocket por documento que distribui operações ordenadas e mensagens efêmeras de presença. O `sync-engine` aplica as operações remotas de forma determinística. O bloqueio de camada raster é arbitrado pelo servidor sobre identificadores opacos.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Canal definido em AsyncAPI; fan-out por documento | `collab` (backend) | TD-001 |
| FR-002 | Mensagens de presença fora do log; descarte ao desconectar | `collab` (backend), `sync-engine` | TD-002 |
| FR-003 | Mensagens efêmeras de seleção | `collab` (backend), `sync-engine` | TD-002 |
| FR-004 | Autor no envelope e em consulta de histórico | `sync-engine` | TD-003 |
| FR-005 | Retomada por cursor da SPEC-021 | `sync-engine`, `collab` (backend) | TD-004 |
| FR-006 | Reconciliação determinística da SPEC-021; testes multi-cliente | `sync-engine`, `history-engine` | TD-005 |
| FR-007 | Serviço de bloqueio por identificador de nó opaco; expiração por inatividade | `collab` (backend) | TD-006 |
| FR-008 | Limite configurável por documento (hipótese: 8) | `collab` (backend) | TD-007 |
| NFR-001 | Fan-out direto após a gravação | `collab` (backend) | — |
| NFR-002 | Testes com 3 clientes simulados | `sync-engine` | — |
| NFR-003 | Teste de ausência no log | `collab` (backend) | — |

## 3. Arquitetura

```
Cliente A ──► collab (WebSocket) ──► Cliente B
  operações: sync (server_seq) ─ persistidas
  presença/cursor/seleção: efêmeras ─ não persistidas
  bloqueio de camada raster: serviço de bloqueio
```

## 4. Modelo de dados

```rust
pub enum Ephemeral { Cursor { x: f32, y: f32 }, Selection { nodes: Vec<NodeId> }, Presence { name: String, color: u32 } }
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| Protocolo de tempo real | `contracts/events/collab.asyncapi.yaml` | Novo contrato AsyncAPI. |
| Envelope | `contracts/document-format/operation.json` | Possível: campos de autoria; exige Change Request. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `sync-engine` | `realtime` | Alterado |
| `history-engine` | Undo local por usuário e operações remotas | Alterado |

## 7. Compatibilidade e migração

O contrato AsyncAPI é versionado; mensagens efêmeras podem evoluir sem migração.

## 8. Decisões técnicas

### TD-001 — Canal por documento
Autenticação, autorização e fan-out.

### TD-002 — Mensagens efêmeras
Separadas do log por tipo e canal.

### TD-003 — Autoria
Usuário e dispositivo no envelope.

### TD-004 — Retomada
Cursor da SPEC-021.

### TD-005 — Reconciliação
Regras da ADR-009 nos clientes.

### TD-006 — Bloqueio de camada
Serviço com expiração.

### TD-007 — Limite de editores
Configurável por documento.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Concorrência raster antes do spike | Bloqueio cooperativo no R3 |
