# SPEC-020: Upload e download por URLs pré-assinadas — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] SPEC-019 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001, T-002 |
| FR-002 | T-003 |
| FR-003 | T-004 |
| FR-004 | T-005 |
| FR-005 | T-006 |
| FR-006 | T-007 |
| FR-007 | T-008 |
| NFR-001 | T-002 |
| NFR-002 | T-004 |

## 3. Tarefas

### T-001 — Contrato da API de blobs
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** SPEC-019 T-002
**Checklist:**
- [ ] Contrato `contracts/api/blobs.yaml`
- [ ] Erros de quota e de permissão
**AC:** Contrato validado.
**Arquivos:** `contracts/api/blobs.yaml`
**Verificação:** `./mvnw test`

### T-002 — URLs pré-assinadas de upload
**Requisito:** FR-001, NFR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-018 T-010
**Checklist:**
- [ ] Validade ≤ 15 min e escopo mínimo
- [ ] Quota verificada antes de assinar
- [ ] Benchmark de emissão
**AC:** A emissão cumpre p95 ≤ 200 ms; quota excedida bloqueia a assinatura.
**Arquivos:** `backend/blobs/src/main/java/com/rabisco/platform/blobs/upload/`
**Verificação:** `./mvnw test`

### T-003 — Consulta em lote por hash
**Requisito:** FR-002
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Resposta com os hashes existentes
**AC:** Hashes existentes são identificados em lote.
**Arquivos:** `backend/blobs/src/main/java/com/rabisco/platform/blobs/exists/`
**Verificação:** `./mvnw test`

### T-004 — Download autorizado
**Requisito:** FR-003, NFR-002
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001, SPEC-018 T-010
**Checklist:**
- [ ] Verificar permissão de leitura
- [ ] Teste de URL expirada e de outro blob
**AC:** Quem não tem permissão não recebe URL; URL expirada é recusada.
**Arquivos:** `backend/blobs/src/main/java/com/rabisco/platform/blobs/download/`
**Verificação:** `./mvnw test`

### T-005 — Upload em partes e retomável
**Requisito:** FR-004
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-002
**Checklist:**
- [ ] Multipart com partes confirmadas
- [ ] Teste de interrupção e retomada
**AC:** Um upload interrompido continua da última parte confirmada.
**Arquivos:** `backend/blobs/src/main/java/com/rabisco/platform/blobs/multipart/`
**Verificação:** `./mvnw test`

### T-006 — Verificação de integridade
**Requisito:** FR-005
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-002, T-004
**Checklist:**
- [ ] Checksum de transporte
- [ ] Teste de blob divergente
**AC:** Um blob divergente é rejeitado.
**Arquivos:** `backend/blobs/src/main/java/com/rabisco/platform/blobs/integrity/`
**Verificação:** `./mvnw test`

### T-007 — Coleta de blobs órfãos
**Requisito:** FR-006
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-002, SPEC-022 T-008
**Checklist:**
- [ ] Contagem de referências e prazo de segurança
- [ ] Tarefa assíncrona
**AC:** Órfãos são removidos só após o prazo; blobs referenciados nunca são removidos.
**Arquivos:** `backend/blobs/src/main/java/com/rabisco/platform/blobs/gc/`
**Verificação:** `./mvnw test`

### T-008 — Download por CDN
**Requisito:** FR-007
**Prioridade:** Could | **Estimativa:** 2h
**Dependências:** T-004
**Checklist:**
- [ ] URLs compatíveis com CDN por ambiente
**AC:** O download por CDN respeita a autorização.
**Arquivos:** `backend/blobs/src/main/resources/cdn.yml`
**Verificação:** `./mvnw test`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-001)
T-004  (após T-001)
T-005  (após T-002)
T-006  (após T-002, T-004)
T-007  (após T-002)
T-008  (após T-004)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Coleta apaga blob em uso | T-007 | Prazo e verificação |
| Provedor indefinido | T-002 | Interface S3-compatível |
