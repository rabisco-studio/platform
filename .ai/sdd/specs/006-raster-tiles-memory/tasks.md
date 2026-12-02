# SPEC-006: Tiles e orçamento de memória — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] Spike (c) revisado por pessoa diferente do autor (DEC-007 decidida).
- [ ] DEC-004 decidida (orçamentos por plataforma).
- [ ] SPEC-001, SPEC-002 e SPEC-003 com `design:approved`.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001 |
| FR-002 | T-002 |
| FR-003 | T-003 |
| FR-004 | T-004 |
| FR-005 | T-005, T-011 |
| FR-006 | T-006 |
| FR-007 | T-007 |
| FR-008 | T-008 |
| FR-009 | T-009 |
| FR-010 | T-010 |
| NFR-001 | T-012 |
| NFR-002 | T-012 |
| NFR-003 | T-012 |

## 3. Tarefas

### T-001 — Grade esparsa de tiles
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** SPEC-001 T-005
**Checklist:**
- [ ] Criar o crate `raster-engine` em `core/raster-engine/`, conforme `docs/architecture/crates.toml`
- [ ] Implementar `TileGrid` (mapa esparso de coordenada para `TileRef`) e a conversão pixel para tile e de volta
- [ ] Tile ausente interpretado como transparente; nenhum armazenamento para ele
**AC:** Uma camada vazia não armazena tiles; as coordenadas de borda (pixels fora do documento) são rejeitadas ou ignoradas conforme a regra definida.
**Arquivos:** `core/raster-engine/src/lib.rs`, `core/raster-engine/src/grid.rs`
**Verificação:** `cargo test -p raster-engine`

### T-002 — Buffer de tile, hash e conteúdo compartilhado
**Requisito:** FR-002
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-015 T-002
**Checklist:**
- [ ] `TileBuffer` em 8 e 16 bits (`PixelFormat` da SPEC-015)
- [ ] Hash BLAKE3 calculado na consolidação, não por dab
- [ ] Tabela de conteúdo por hash com contagem de referências (`Arc<TileData>`)
- [ ] Teste: dois tiles idênticos em camadas diferentes compartilham uma única cópia
**AC:** O conteúdo idêntico ocupa uma única cópia em memória; o hash coincide com o BLAKE3 de referência.
**Arquivos:** `core/raster-engine/src/buffer.rs`
**Verificação:** `cargo test -p raster-engine`

### T-003 — Orçamento de memória
**Requisito:** FR-003
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] `MemoryBudget` em bytes, somando CPU e estimativa de GPU
- [ ] Orçamentos por plataforma lidos da configuração (valores iniciais: 512, 256 e 128 MiB)
- [ ] Limite rígido de trabalho de 1,5 GB em R-A no desktop
- [ ] Entrada `on_memory_pressure(level)` que reduz o limite temporariamente
**AC:** O total nunca ultrapassa o limite configurado em um teste de preenchimento.
**Arquivos:** `core/raster-engine/src/budget.rs`
**Verificação:** `cargo test -p raster-engine`

### T-004 — Cache com LRU, estados e fixação
**Requisito:** FR-004
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-002, T-003
**Checklist:**
- [ ] `TileCache` com estados (carregando, limpo, sujo) e contador de fixação
- [ ] Lista LRU apenas com candidatos removíveis (limpos, não visíveis, não fixados)
- [ ] Remoção até voltar ao orçamento
- [ ] Teste: tile sujo, visível ou fixado nunca é removido
**AC:** Em um teste com 600 tiles limpos e limite de 512 MiB, os menos recentes saem; os demais ficam.
**Arquivos:** `core/raster-engine/src/cache.rs`
**Verificação:** `cargo test -p raster-engine`

### T-005 — Releitura assíncrona de tiles removidos
**Requisito:** FR-005
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-004, SPEC-002 T-006
**Checklist:**
- [ ] Fila de releitura via `TileStore` em tarefa de segundo plano; pedidos duplicados fundidos
- [ ] Enquanto carrega, devolver o nível de detalhe menor ou "ausente por um quadro"
- [ ] Erro de leitura entregue ao chamador (recuperação da SPEC-002); nenhum conteúdo inventado
**AC:** Um tile removido é relido sem bloquear o laço de quadros; o erro de leitura é propagado.
**Arquivos:** `core/raster-engine/src/cache.rs`, `core/raster-engine/src/load.rs`
**Verificação:** `cargo test -p raster-engine`

### T-006 — Conjunto de tiles sujos e write-back por commit
**Requisito:** FR-006
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-004, SPEC-002 T-004
**Checklist:**
- [ ] `DirtySet` entregue ao `document-engine` para montar o `CommitBatch`
- [ ] Marcar como limpo somente após a confirmação do commit
- [ ] Commit antecipado quando a fração de tiles sujos passar de um limite configurável
- [ ] Teste: falha de commit mantém os tiles sujos
**AC:** Nenhum tile é marcado como limpo antes da confirmação do commit.
**Arquivos:** `core/raster-engine/src/dirty.rs`
**Verificação:** `cargo test -p raster-engine`

### T-007 — Compartilhamento de tiles com o histórico
**Requisito:** FR-007
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-002, SPEC-003 T-001
**Checklist:**
- [ ] Registros inversos do histórico guardam `Arc<TileData>` ou hash, sem cópia
- [ ] Teste: desfazer e refazer um traço não duplica tiles inalterados
**AC:** A contagem de referências do conteúdo compartilhado coincide com o esperado após Undo e Redo.
**Arquivos:** `core/raster-engine/src/buffer.rs`
**Verificação:** `cargo test -p raster-engine`

### T-008 — Pré-carga ao redor da visão
**Requisito:** FR-008
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-005
**Checklist:**
- [ ] `Prefetcher` com um anel de tiles ao redor da visão, deslocado na direção do movimento
- [ ] Limitar a pré-carga a uma fração do orçamento livre
- [ ] Teste: pré-carga não faz o total exceder o orçamento
**AC:** Em uma rolagem simulada, a taxa de acerto sobe e o orçamento nunca é ultrapassado.
**Arquivos:** `core/raster-engine/src/prefetch.rs`
**Verificação:** `cargo test -p raster-engine`

### T-009 — Resposta à pressão de memória
**Requisito:** FR-009
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-005
**Checklist:**
- [ ] Reduzir o orçamento e remover tiles limpos até o novo limite
- [ ] Restaurar o limite quando a pressão passar
- [ ] Teste: sob pressão simulada, 0 tiles sujos são perdidos
**AC:** Após `on_memory_pressure`, o total cai ao novo limite sem perda de dados.
**Arquivos:** `core/raster-engine/src/budget.rs`
**Verificação:** `cargo test -p raster-engine`

### T-010 — Camada fria comprimida
**Requisito:** FR-010
**Prioridade:** Could | **Estimativa:** 3h
**Dependências:** T-005, T-002
**Checklist:**
- [ ] Segundo nível com tiles limpos comprimidos em zstd nível 3
- [ ] Ativar somente se a medição mostrar ganho (ver T-012)
- [ ] Teste: ida e volta comprime e descomprime com o mesmo hash
**AC:** Um tile frio volta com o mesmo hash; o ganho ou a falta dele fica registrado.
**Arquivos:** `core/raster-engine/src/cold.rs`
**Verificação:** `cargo test -p raster-engine`

### T-011 — Adaptador TileSource para o render
**Requisito:** FR-005
**Prioridade:** Must | **Estimativa:** 2h
**Dependências:** T-004, SPEC-004 T-003
**Checklist:**
- [ ] Implementar `TileSource` (SPEC-004) sobre o `TileCache`
- [ ] Teste de integração: render de teste lê tiles do cache real
**AC:** O render da SPEC-004 desenha uma camada lendo do `TileCache`, no lugar do `TileSource` em memória.
**Arquivos:** `core/raster-engine/src/source.rs`
**Verificação:** `cargo test -p raster-engine`

### T-012 — Testes de memória, estresse e benchmarks
**Requisito:** NFR-001, NFR-002, NFR-003
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-005, T-006
**Checklist:**
- [ ] Teste de R-A com 30 camadas preenchidas: memória de trabalho ≤ 1,5 GB
- [ ] Estresse: 10.000 ciclos de pintura, remoção forçada e releitura; 0 tiles perdidos, 0 hashes divergentes
- [ ] Benchmark de acerto (≤ 50 µs) e de leitura do viewport (50 tiles ≤ 100 ms)
- [ ] Registrar o hardware usado (DEC-004)
**AC:** Os três critérios numéricos passam no desktop de referência.
**Arquivos:** `core/raster-engine/tests/stress.rs`, `core/raster-engine/benches/cache.rs`
**Verificação:** `cargo test -p raster-engine --release && cargo bench -p raster-engine`

## 4. Ordem de execução

```
T-001 ──┬─ T-002 ──┬─ T-004 ──┬─ T-005 ──┬─ T-008
        │          │          │          ├─ T-009
        └─ T-003 ──┘          │          └─ T-010
                              ├─ T-006
                              └─ T-011
T-002 ── T-007
T-005 + T-006 ── T-012
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Contenção de bloqueio no cache | T-004, T-012 | Estruturas por camada e medição |
| Orçamento de GPU subestimado | T-003 | Fator de segurança e medição no spike (a) |
| Commit lento acumula tiles sujos | T-006 | Commit antecipado por limite |
| Pressão de memória em mobile | T-009 | Testes no R4 |
