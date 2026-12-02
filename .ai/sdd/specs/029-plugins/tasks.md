# SPEC-029: Plugins WASM (ADR-012) — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] ADR-012 aprovada.
- [ ] Política de distribuição de plugins decidida.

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
| FR-008 | T-003 |
| NFR-001 | T-002, T-009 |
| NFR-002 | T-009 |

## 3. Tarefas

### T-001 — Avaliar runtimes WASM e criar a interface do runtime
**Requisito:** FR-001
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** SPEC-005 T-007
**Checklist:**
- [ ] Comparar licença, tamanho, iOS sem JIT e navegador
- [ ] Criar `plugin-engine` conforme `docs/architecture/crates.toml`
- [ ] Interface do runtime
**AC:** Decisão registrada com licenças verificadas; interface criada.
**Arquivos:** `core/plugin-engine/src/lib.rs`
**Verificação:** `cargo test -p plugin-engine`

### T-002 — Sandbox com limites de memória e de tempo
**Requisito:** FR-001, NFR-001
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Limites configuráveis
- [ ] Interrupção segura
- [ ] Suíte adversarial inicial
**AC:** Plugins que excedem limites são interrompidos sem afetar o editor.
**Arquivos:** `core/plugin-engine/src/sandbox.rs`
**Verificação:** `cargo test -p plugin-engine`

### T-003 — Modelo de capacidades e consentimento
**Requisito:** FR-002, FR-008
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-002
**Checklist:**
- [ ] Verificação por chamada
- [ ] Revogação
- [ ] Registro local de uso e consentimento para rede
**AC:** Chamadas sem capacidade são negadas e registradas.
**Arquivos:** `core/plugin-engine/src/capability.rs`
**Verificação:** `cargo test -p plugin-engine`

### T-004 — Contrato da API de plugins
**Requisito:** FR-003
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Definir `contracts/plugin-api/plugin.wit`
- [ ] Testes de conformidade
- [ ] Política de compatibilidade
**AC:** O contrato é validado e a conformidade passa.
**Arquivos:** `contracts/plugin-api/plugin.wit`
**Verificação:** `cargo test -p plugin-engine`

### T-005 — Adaptador da interface Tool
**Requisito:** FR-004
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-004, SPEC-005 T-007
**Checklist:**
- [ ] Registrar ferramentas de plugin
- [ ] Mesma interface das ferramentas internas
**AC:** Uma ferramenta de plugin aparece e funciona como as internas.
**Arquivos:** `core/plugin-engine/src/tool.rs`
**Verificação:** `cargo test -p plugin-engine`

### T-006 — Host: alterações só por operações
**Requisito:** FR-005
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-003, T-004, SPEC-003 T-009
**Checklist:**
- [ ] Comandos do host geram operações
- [ ] Teste: não há escrita direta na árvore
**AC:** Toda alteração por plugin é desfazível e auditável.
**Arquivos:** `core/document-engine/src/plugin_host.rs`
**Verificação:** `cargo test -p document-engine`

### T-007 — Manifesto e verificação de integridade
**Requisito:** FR-006
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-004
**Checklist:**
- [ ] Manifesto
- [ ] Verificação de hash antes do carregamento
**AC:** Um pacote adulterado é recusado.
**Arquivos:** `core/plugin-engine/src/manifest.rs`
**Verificação:** `cargo test -p plugin-engine`

### T-008 — Ciclo de vida e isolamento de falhas
**Requisito:** FR-007
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-002, T-007
**Checklist:**
- [ ] Instalar, ativar, desativar e remover
- [ ] Falha de plugin não derruba o editor
- [ ] Benchmark de ativação
**AC:** A ativação cumpre ≤ 200 ms; falhas ficam isoladas.
**Arquivos:** `core/plugin-engine/src/lifecycle.rs`
**Verificação:** `cargo test -p plugin-engine`

### T-009 — Suíte adversarial e benchmark do host
**Requisito:** NFR-001, NFR-002
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-003, T-006
**Checklist:**
- [ ] Testes de escape do sandbox
- [ ] Benchmark de chamada ao host
**AC:** 0 escapes; sobrecarga ≤ 50 µs por chamada (hipótese).
**Arquivos:** `core/plugin-engine/tests/adversarial.rs`
**Verificação:** `cargo test -p plugin-engine`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-002)
T-004  (após T-001)
T-005  (após T-004)
T-006  (após T-003, T-004)
T-007  (após T-004)
T-008  (após T-002, T-007)
T-009  (após T-003, T-006)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Runtime inadequado para iOS | T-001 | Avaliar interpretador sem JIT |
| Escape do sandbox | T-009 | Suíte adversarial |
