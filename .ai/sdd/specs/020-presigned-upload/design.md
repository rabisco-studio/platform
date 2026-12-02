# SPEC-020: Upload e download por URLs pré-assinadas — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O módulo `blobs` autoriza, verifica quota e assina URLs; o cliente fala direto com o object storage. A integridade é verificada por soma de verificação de transporte e pelo hash de conteúdo no cliente.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Assinatura por blob com expiração ≤ 15 minutos e condições de tamanho e checksum | `blobs` | TD-001 |
| FR-002 | Consulta em lote por hash | `blobs` | TD-002 |
| FR-003 | Verificação de permissão (`Authorizer`) por documento antes de assinar | `blobs` | TD-003 |
| FR-004 | Upload multipart do object storage com lista de partes confirmadas | `blobs` | TD-004 |
| FR-005 | Checksum de transporte no upload; verificação do hash de conteúdo no cliente | `blobs` | TD-005 |
| FR-006 | Coleta de lixo por contagem de referências e prazo | `blobs` | TD-006 |
| FR-007 | URLs de download compatíveis com CDN | `blobs` | TD-007 |
| NFR-001 | Assinatura local sem chamada de rede ao armazenamento | `blobs` | — |
| NFR-002 | Teste de segurança no CI | `blobs` | — |

## 3. Arquitetura

```
Cliente ──► blobs (autoriza, quota, assina) ──► URL pré-assinada
Cliente ──► object storage (bytes)
```

## 4. Modelo de dados

```java
public record UploadGrant(String blobHash, URI url, Instant expiresAt, long maxBytes, String checksumAlgo) {}
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| API de blobs | `contracts/api/blobs.yaml` | Novo contrato OpenAPI. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| — | Backend Java: `com.rabisco.platform.blobs` | Novo (backend) |

## 7. Compatibilidade e migração

Blobs são imutáveis e endereçados por hash; sem migração.

## 8. Decisões técnicas

### TD-001 — Assinatura mínima
Cada URL limita chave, tamanho e checksum.

### TD-002 — Consulta por hash
Em lote, para pular reenvios.

### TD-003 — Download autorizado
Permissão verificada antes de assinar.

### TD-004 — Multipart retomável
Partes confirmadas persistidas.

### TD-005 — Integridade
Checksum de transporte mais BLAKE3 no cliente.

### TD-006 — Coleta de órfãos
Tarefa assíncrona com prazo.

### TD-007 — CDN
Assinatura compatível.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Provedor indefinido (DEC-005) | Interface S3-compatível |
