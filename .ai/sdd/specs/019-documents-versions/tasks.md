# SPEC-019: Documentos, biblioteca, versões, quotas e backup na nuvem — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] Q-001 respondida pelo PO em 2026-12-02.
- [ ] SPEC-018 e SPEC-022 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001 |
| FR-002 | T-003 |
| FR-003 | T-004 |
| FR-004 | T-005 |
| FR-005 | T-002 |
| FR-006 | T-006 |
| FR-007 | T-007 |
| FR-008 | T-001 |
| FR-009 | T-006 |
| NFR-001 | T-007 |
| NFR-002 | T-008 |

## 3. Tarefas

### T-001 — Modelo de dados e contrato de documentos
**Requisito:** FR-001, FR-008
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** SPEC-018 T-010, SPEC-022 T-001
**Checklist:**
- [ ] Tabelas de documentos e membros
- [ ] Contrato `contracts/api/documents.yaml`
**AC:** Migração aplicada e contrato validado.
**Arquivos:** `contracts/api/documents.yaml`
**Verificação:** `./mvnw test`

### T-002 — QuotaService
**Requisito:** FR-005
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Contagem por hash de blobs únicos
- [ ] Erro de quota claro
- [ ] Teste: leitura e edição local não são bloqueadas
**AC:** Gravações acima da quota são rejeitadas; leitura segue.
**Arquivos:** `backend/documents/src/main/java/com/rabisco/platform/documents/quota/`
**Verificação:** `./mvnw test`

### T-003 — Posição de cabeça e salvamento automático
**Requisito:** FR-002
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Atualização atômica de `head_seq`
**AC:** O `head_seq` avança junto com o lote aceito.
**Arquivos:** `backend/documents/src/main/java/com/rabisco/platform/documents/head/`
**Verificação:** `./mvnw test`

### T-004 — Versões: instantâneos e log
**Requisito:** FR-003
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, T-003
**Checklist:**
- [ ] Tabela de versões com soma de verificação
- [ ] Registro de autor
**AC:** Cada versão tem identificador, soma de verificação, documento e autor.
**Arquivos:** `backend/documents/src/main/java/com/rabisco/platform/documents/versions/`
**Verificação:** `./mvnw test`

### T-005 — Restauração de versão
**Requisito:** FR-004
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-004, SPEC-022 T-005
**Checklist:**
- [ ] Nova versão com conteúdo antigo
- [ ] Evento de auditoria
**AC:** O histórico permanece intacto após a restauração.
**Arquivos:** `backend/documents/src/main/java/com/rabisco/platform/documents/restore/`
**Verificação:** `./mvnw test`

### T-006 — Retenção e exclusão lógica
**Requisito:** FR-006, FR-009
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-004, SPEC-022 T-008
**Checklist:**
- [ ] Política por workspace
- [ ] Poda assíncrona
- [ ] Exclusão lógica e remoção definitiva
**AC:** Versões marcadas nunca são podadas; a remoção definitiva obedece ao prazo.
**Arquivos:** `backend/documents/src/main/java/com/rabisco/platform/documents/retention/`
**Verificação:** `./mvnw test`

### T-007 — Backup, recuperação e exercício
**Requisito:** FR-007, NFR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-022 T-003
**Checklist:**
- [ ] Recuperação para ponto no tempo
- [ ] Replicação de blobs
- [ ] Exercício documentado de RPO e RTO
**AC:** O exercício comprova RPO ≤ 5 min e RTO ≤ 4 h.
**Arquivos:** `backend/documents/docs/recovery.md`
**Verificação:** `./mvnw verify`

### T-008 — Listagem da biblioteca com desempenho
**Requisito:** NFR-002
**Prioridade:** Must | **Estimativa:** 2h
**Dependências:** T-001
**Checklist:**
- [ ] Paginação e índices
- [ ] Benchmark de 1.000 documentos
**AC:** A listagem cumpre p95 ≤ 300 ms.
**Arquivos:** `backend/documents/src/main/java/com/rabisco/platform/documents/library/`
**Verificação:** `./mvnw test`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-001)
T-004  (após T-001, T-003)
T-005  (após T-004)
T-006  (após T-004)
T-007  (após T-001)
T-008  (após T-001)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Instantâneos inconsistentes | T-004 | Validação na restauração |
| Exercício de recuperação adiado | T-007 | Marco obrigatório antes do R2 |
