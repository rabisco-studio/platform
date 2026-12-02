# SPEC-019: Documentos, biblioteca, versões, quotas e backup na nuvem — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O módulo `documents` guarda metadados e versões no PostgreSQL e referencia blobs por hash no object storage. O `QuotaService` mede o uso; a restauração cria novas versões; o backup replica banco e blobs.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Tabelas de documentos e de membros no PostgreSQL | `documents` | TD-001 |
| FR-002 | Atualização atômica de `head_seq` na aceitação do lote | `documents` | TD-002 |
| FR-003 | Tabela de versões apontando para blobs por hash | `documents` | TD-003 |
| FR-004 | Restauração como nova versão; auditoria | `documents` | TD-004 |
| FR-005 | `QuotaService` consultado antes de registrar blobs; contagem por hash | `documents` | TD-005 |
| FR-006 | Política de retenção com tarefa assíncrona de poda | `documents` | TD-006 |
| FR-007 | Recuperação para ponto no tempo do banco e replicação do object storage | `documents`, `platform` | TD-007 |
| FR-008 | Referências por hash no banco; conteúdo no object storage | `documents` | TD-001 |
| FR-009 | Estado `deleted_at` e tarefa de remoção definitiva | `documents` | TD-006 |
| NFR-001 | Exercício trimestral documentado | `documents`, `platform` | — |
| NFR-002 | Índices e paginação | `documents` | — |

## 3. Arquitetura

```
Cliente ──► documents (biblioteca, versões, quota)
documents ──► PostgreSQL (metadados) e object storage (blobs por hash)
QuotaService ◄── blobs (SPEC-020)
```

## 4. Modelo de dados

```java
public record DocumentVersion(UUID id, UUID documentId, long headSeq, String snapshotHash, String checksum, UUID authorId, Instant at) {}
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| API de documentos | `contracts/api/documents.yaml` | Novo contrato OpenAPI. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| — | Backend Java: `com.rabisco.platform.documents` | Novo (backend) |

## 7. Compatibilidade e migração

Esquema por migrações; versões de documento referenciam blobs imutáveis.

## 8. Decisões técnicas

### TD-001 — Metadados e blobs separados
Banco relacional para metadados; object storage para conteúdo por hash.

### TD-002 — `head_seq` atômico
Atualizado na mesma transação da aceitação do lote.

### TD-003 — Versões
Instantâneo mais log; instantâneos gerados pelo cliente (Q-001).

### TD-004 — Restauração
Nova versão apontando para o instantâneo antigo.

### TD-005 — Quota
`QuotaService` com contagem por hash.

### TD-006 — Retenção
Poda assíncrona respeitando versões marcadas.

### TD-007 — Backup
Recuperação para ponto no tempo e replicação de blobs.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Q-001 sem resposta | Decidir antes do `design:approved` |
