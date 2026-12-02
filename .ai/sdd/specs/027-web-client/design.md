# SPEC-027: Cliente web (ADR-004) — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O core Rust compilado para WASM roda no navegador com WebGPU. O armazenamento usa SQLite em WASM sobre OPFS sem WAL, com bloqueio entre abas. A casca de interface (React ou Flutter web, a decidir pelo spike (e)) é fina e conversa com o core por uma ponte.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Build WASM do core; seleção de backend em tempo de execução | Cliente web; `render-engine` | TD-001 |
| FR-002 | VFS de OPFS escolhido pelo design; `synchronous` adequado ao diário de reversão | `file-engine` (modo web) | TD-002 |
| FR-003 | Bloqueio entre abas (Web Locks) e verificação na abertura | Cliente web | TD-003 |
| FR-004 | Verificação de recursos na inicialização | Cliente web | TD-004 |
| FR-005 | Service worker e versionamento do cache | Cliente web | TD-005 |
| FR-006 | Camada de arquivos com duas implementações | Cliente web | TD-006 |
| FR-007 | Solicitar persistência e monitorar a cota | Cliente web | TD-007 |
| FR-008 | Ponte de eventos de ponteiro para o `input-engine` | Cliente web; `input-engine` | TD-008 |
| NFR-001 | Orçamentos medidos no CI | Cliente web | — |
| NFR-002 | Benchmark em navegador | Cliente web | — |

## 3. Arquitetura

```
Interface web ──► ponte ──► core (WASM)
render-engine ──► WebGPU (ou modo reduzido)
file-engine (modo web) ──► SQLite WASM + OPFS (diário de reversão)
```

## 4. Modelo de dados

Modo de armazenamento: `StorageMode { Native(Wal), Web(RollbackJournal) }`, definido na ADR-007 e na SPEC-002.

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| Formato `.rbsc` | `contracts/document-format/rbsc-schema-v1.sql` | Nenhuma mudança de schema; o modo web muda apenas as opções de armazenamento. A ADR-007 e a SPEC-002 precisam registrar o modo web. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `file-engine` | Modo web (OPFS) | Alterado |
| `render-engine` | Backend WebGPU e modo reduzido | Alterado |

## 7. Compatibilidade e migração

O arquivo `.rbsc` é o mesmo no desktop e na web; o que muda é o modo de diário.

## 8. Decisões técnicas

### TD-001 — Build WASM
Core compilado para `wasm32` com recursos selecionados.

### TD-002 — SQLite em OPFS
Diário de reversão e `synchronous` conforme a medição do spike (c).

### TD-003 — Bloqueio entre abas
Web Locks e verificação na abertura.

### TD-004 — Detecção de recursos
Checagem inicial com mensagens claras.

### TD-005 — PWA
Service worker versionado.

### TD-006 — Arquivos
Duas implementações atrás de uma interface.

### TD-007 — Persistência
Solicitação de armazenamento persistente e monitoramento de cota.

### TD-008 — Entrada de caneta
Eventos de ponteiro.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Spike (e) sem resposta | Não aprovar o design antes da ADR-004 |
