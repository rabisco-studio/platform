# SPEC-027: Cliente web (ADR-004) — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] ADR-004 aprovada com o resultado do spike (e).
- [ ] ADR-007 atualizada com o modo web.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001, T-002 |
| FR-002 | T-003 |
| FR-003 | T-004 |
| FR-004 | T-005 |
| FR-005 | T-008 |
| FR-006 | T-008 |
| FR-007 | T-007 |
| FR-008 | T-006 |
| NFR-001 | T-009 |
| NFR-002 | T-006 |

## 3. Tarefas

### T-001 — Build WASM do core e carregamento
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** Spike (e) concluído, SPEC-004 T-001
**Checklist:**
- [ ] Compilar o core para `wasm32`
- [ ] Carregamento e inicialização
**AC:** O core inicializa no navegador.
**Arquivos:** `clients/web/README.md`
**Verificação:** `npm test`

### T-002 — Renderização WebGPU e modo reduzido
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-004 T-014
**Checklist:**
- [ ] Backend WebGPU
- [ ] Modo reduzido sem compute
**AC:** O documento é renderizado nos dois modos.
**Arquivos:** `clients/web/src/render/`
**Verificação:** `npm test`

### T-003 — Persistência SQLite WASM em OPFS
**Requisito:** FR-002
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-002 T-002
**Checklist:**
- [ ] VFS de OPFS
- [ ] Diário de reversão
- [ ] Verificação de integridade
- [ ] Teste de fechamento forçado
**AC:** 0 corrupções nos testes de fechamento forçado.
**Arquivos:** `clients/web/src/storage/`
**Verificação:** `npm test`

### T-004 — Bloqueio entre abas
**Requisito:** FR-003
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-003
**Checklist:**
- [ ] Web Locks na abertura
- [ ] Segunda aba somente leitura com aviso
**AC:** Duas abas nunca escrevem no mesmo documento.
**Arquivos:** `clients/web/src/storage/locks.ts`
**Verificação:** `npm test`

### T-005 — Detecção de recursos e mensagens
**Requisito:** FR-004
**Prioridade:** Must | **Estimativa:** 2h
**Dependências:** T-001
**Checklist:**
- [ ] Checar WebGPU, WASM, OPFS e isolamento
- [ ] Mensagens claras
**AC:** Navegador sem recurso mostra a mensagem correta.
**Arquivos:** `clients/web/src/support.ts`
**Verificação:** `npm test`

### T-006 — Entrada de caneta, mouse e toque
**Requisito:** FR-008, NFR-002
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Eventos de ponteiro com pressão e inclinação
- [ ] Benchmark de latência
**AC:** A latência fica dentro da meta do spike (e).
**Arquivos:** `clients/web/src/input/`
**Verificação:** `npm test`

### T-007 — Armazenamento persistente e cota
**Requisito:** FR-007
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-003
**Checklist:**
- [ ] Solicitar persistência
- [ ] Monitorar a cota e avisar sobre risco de remoção
**AC:** O usuário é avisado quando o documento não está na nuvem e há risco.
**Arquivos:** `clients/web/src/storage/quota.ts`
**Verificação:** `npm test`

### T-008 — PWA offline e arquivos
**Requisito:** FR-005, FR-006
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-003
**Checklist:**
- [ ] Service worker versionado
- [ ] Acesso a arquivos com alternativa por download e envio
**AC:** O app abre offline; arquivos funcionam nas duas rotas.
**Arquivos:** `clients/web/src/pwa/`
**Verificação:** `npm test`

### T-009 — Orçamentos de tamanho e de TTI no CI
**Requisito:** NFR-001
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-002
**Checklist:**
- [ ] Medir pacote compactado e TTI
- [ ] Falhar o CI acima da meta
**AC:** O CI mede e aplica as metas definidas a partir do spike (e).
**Arquivos:** `clients/web/ci/budgets.json`
**Verificação:** `npm test`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-001)
T-004  (após T-003)
T-005  (após T-001)
T-006  (após T-001)
T-007  (após T-003)
T-008  (após T-003)
T-009  (após T-002)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Spike (e) pendente | T-001 | ADR-004 antes do design |
| WebGPU ausente | T-002 | Modo reduzido |
| Aba dupla | T-004 | Web Locks |
