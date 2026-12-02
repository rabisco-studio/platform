# SPEC-029: Plugins WASM (ADR-012) — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O `plugin-engine` carrega componentes WASM em sandbox, verifica capacidades em cada chamada ao host e adapta as ferramentas do plugin à interface `Tool`. O `document-engine` implementa o host e só aceita pedidos que se tornam operações.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Runtime WASM com limites; sem importações nativas | `plugin-engine` | TD-001 |
| FR-002 | Modelo de capacidades verificado em cada chamada ao host | `plugin-engine` | TD-002 |
| FR-003 | Interface de componentes WASM (WIT) versionada | `plugin-engine`, contrato | TD-003 |
| FR-004 | Adaptador de `Tool` para plugin | `plugin-engine`, `core-domain` | TD-004 |
| FR-005 | Host oferece apenas comandos que geram operações (P-03) | `document-engine`, `plugin-engine` | TD-005 |
| FR-006 | Manifesto e verificação de hash; assinatura a definir pela política de distribuição | `plugin-engine` | TD-006 |
| FR-007 | Gestão de ciclo de vida e isolamento de falhas | `plugin-engine`, interface | TD-007 |
| FR-008 | Registro local de uso de capacidades e consentimento para rede | `plugin-engine` | TD-002 |
| NFR-001 | Testes de escape do sandbox | `plugin-engine` | — |
| NFR-002 | Benchmarks do host | `plugin-engine` | — |

## 3. Arquitetura

```
Plugin (WASM, sandbox) ──► host (capacidades) ──► document-engine ──► Operation (SPEC-003)
plugin-engine: carregamento, limites, manifesto, integridade
```

## 4. Modelo de dados

```rust
pub enum Capability { ReadDocument, CreateLayer, Network, Clipboard }
pub struct PluginManifest { pub name: String, pub version: String, pub api_version: String, pub capabilities: Vec<Capability>, pub sha256: String }
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| API de plugins | `contracts/plugin-api/plugin.wit` | Novo contrato versionado (interface de componentes WASM) com testes de conformidade. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `plugin-engine` | runtime, capacidades, manifesto | Novo (Fase 8) |
| `document-engine` | Host de plugins | Alterado |

## 7. Compatibilidade e migração

A API tem versão semântica; plugins declaram a versão suportada e versões antigas permanecem carregáveis conforme a política de compatibilidade.

## 8. Decisões técnicas

### TD-001 — Runtime isolado
Interface própria sobre o runtime escolhido.

### TD-002 — Capacidades
Verificadas em cada chamada.

### TD-003 — API em WIT
Contrato versionado com conformidade.

### TD-004 — Adaptador de `Tool`
Plugins usam a mesma interface das ferramentas internas.

### TD-005 — Operações como única escrita
O host não expõe escrita direta.

### TD-006 — Manifesto e integridade
Hash verificado antes do carregamento.

### TD-007 — Isolamento de falhas
Limites de memória e tempo; interrupção segura.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Runtime inadequado para iOS | Avaliar interpretador sem JIT na primeira tarefa |
