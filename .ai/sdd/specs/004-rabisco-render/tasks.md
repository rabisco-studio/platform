# SPEC-004: Render de camadas raster e vetor no mesmo canvas — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] Q-001 respondida pelo PO em 2026-12-02; desempenho confirmado no spike (a).
- [ ] Spike (a) concluído e revisado; dispositivos de referência definidos (DEC-004).
- [ ] ADR-002 aprovada.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001 |
| FR-002 | T-003, T-004, T-009 |
| FR-003 | T-005, T-006 |
| FR-004 | T-007 |
| FR-005 | T-008 |
| FR-006 | T-010 |
| FR-007 | T-011 |
| FR-008 | T-012 |
| FR-009 | T-002 |
| FR-010 | T-013 |
| FR-011 | T-013 |
| NFR-001 | T-014 |
| NFR-002 | T-014 |
| NFR-003 | T-014 |
| NFR-004 | T-014 |

## 3. Tarefas

### T-001 — Scaffold do render-engine e GpuContext
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** SPEC-001 T-001, Spike (a) concluído
**Checklist:**
- [ ] Criar o crate `render-engine` em `core/render-engine/`, conforme `docs/architecture/crates.toml`
- [ ] Implementar `GpuContext` (instância, adaptador, dispositivo, fila) sobre wgpu, com versão fixada
- [ ] Seleção de backend por plataforma (Metal, Vulkan, DX12) e modo headless
- [ ] Registrar versão do wgpu e licença na lista de dependências verificadas
**AC:** `GpuContext` é criado em modo headless no CI e em janela no desktop; a SPEC-005 consegue importá-lo.
**Arquivos:** `core/render-engine/src/lib.rs`, `core/render-engine/src/gpu.rs`
**Verificação:** `cargo test -p render-engine`

### T-002 — Render fora da tela e leitura de volta
**Requisito:** FR-009
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Alvo de render fora da tela com leitura de volta (documento, prancheta ou região)
- [ ] Harness de golden images com comparação por canal e relatório da diferença máxima
- [ ] Teste: dois renders do mesmo documento na mesma GPU produzem os mesmos bytes
**AC:** O harness compara um render com uma imagem de referência e informa a diferença máxima por canal.
**Arquivos:** `core/render-engine/src/offscreen.rs`, `core/render-engine/tests/golden.rs`
**Verificação:** `cargo test -p render-engine`

### T-003 — Desenho de camadas raster por tiles
**Requisito:** FR-002
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-002, SPEC-001 T-005
**Checklist:**
- [ ] Definir o trait `TileSource` e `TileHandle` em `core-domain`
- [ ] Pipeline de desenho de quads texturizados com um tile por quad
- [ ] Implementação de teste de `TileSource` em memória (o cache real é da SPEC-006)
- [ ] Golden image: uma camada raster com 4 tiles
**AC:** Uma camada raster com tiles conhecidos é desenhada com a diferença ≤ 2/255 em relação à referência.
**Arquivos:** `core/render-engine/src/raster.rs`, `core/render-engine/tests/raster.rs`
**Verificação:** `cargo test -p render-engine`

### T-004 — Travessia da árvore e lista de desenho
**Requisito:** FR-002
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-003, SPEC-001 T-002
**Checklist:**
- [ ] Travessia DFS que gera `DrawList` com transformação acumulada, opacidade e visibilidade
- [ ] Nós ocultos e filhos de nós ocultos não entram na lista
- [ ] Teste: árvore com rotação no pai e escala no filho (golden image da SPEC-001 AC-008)
**AC:** A lista de desenho reflete a ordem, a visibilidade e as transformações herdadas.
**Arquivos:** `core/render-engine/src/draw_list.rs`
**Verificação:** `cargo test -p render-engine`

### T-005 — Modos de mesclagem separáveis e Porter-Duff
**Requisito:** FR-003
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-004, SPEC-015 T-003
**Checklist:**
- [ ] Shaders WGSL para Normal, Multiply, Screen, Overlay, Darken, Lighten, ColorDodge, ColorBurn, HardLight, SoftLight, Difference e Exclusion
- [ ] `DestinationIn` e `DestinationOut` (usados por máscaras)
- [ ] Mesclagem no espaço declarado (perceptual ou linear)
- [ ] Um golden image por modo, contra a referência em CPU
**AC:** Cada modo implementado fica a ≤ 2/255 da referência em CPU.
**Arquivos:** `core/render-engine/src/blend.rs`, `core/render-engine/src/shaders/blend.wgsl`
**Verificação:** `cargo test -p render-engine`

### T-006 — Modos de mesclagem não separáveis
**Requisito:** FR-003
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-005
**Checklist:**
- [ ] Hue, Saturation, Color e Luminosity com as funções de luminância e saturação do W3C
- [ ] Golden image por modo, contra a referência em CPU
- [ ] Teste: os 19 modos do conjunto R1 estão todos cobertos
**AC:** Os quatro modos ficam a ≤ 2/255 da referência; a lista de 19 modos é completa.
**Arquivos:** `core/render-engine/src/shaders/blend_nonsep.wgsl`
**Verificação:** `cargo test -p render-engine`

### T-007 — Grupos isolados
**Requisito:** FR-004
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-005
**Checklist:**
- [ ] Passe de grupo em textura intermediária com tamanho da região visível
- [ ] `PassThrough` compõe os filhos diretamente, sem passe extra
- [ ] Golden images: o mesmo conteúdo em grupo isolado e em `PassThrough` difere
- [ ] Limite de profundidade de 64 níveis respeitado
**AC:** Isolado e `PassThrough` produzem resultados diferentes e corretos nos golden images.
**Arquivos:** `core/render-engine/src/group.rs`
**Verificação:** `cargo test -p render-engine`

### T-008 — Máscaras e clipping paths
**Requisito:** FR-005
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-007, SPEC-001 T-007
**Checklist:**
- [ ] Textura de cobertura para máscara raster
- [ ] Máscara vetorial e clipping path rasterizados para a mesma textura
- [ ] Máscara aplicável a qualquer nó não-Document
- [ ] Golden images: máscara raster e clipping path vetorial
**AC:** As camadas com máscara e com clipping aparecem recortadas como na referência.
**Arquivos:** `core/render-engine/src/mask.rs`
**Verificação:** `cargo test -p render-engine`

### T-009 — Camadas vetoriais e imagens incorporadas
**Requisito:** FR-002
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-004, SPEC-001 T-006
**Checklist:**
- [ ] Definir `VectorDrawList` em `core-domain`
- [ ] Pipeline de triângulos com cor sólida e gradiente linear
- [ ] Desenho de `EmbeddedImage` como quad texturizado
- [ ] Golden image com listas de desenho feitas à mão (retângulo, elipse aproximada, triângulo)
**AC:** Raster e vetor intercalados aparecem na ordem da árvore (golden image).
**Arquivos:** `core/render-engine/src/vector.rs`
**Verificação:** `cargo test -p render-engine`

### T-010 — Visão, pan, zoom e níveis de detalhe
**Requisito:** FR-006
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-003
**Checklist:**
- [ ] `Viewport` com matriz de visão (pan, zoom, rotação)
- [ ] Seleção dos tiles visíveis
- [ ] Mipmaps de tile sob demanda, nível escolhido pela escala
- [ ] Teste: zoom de 25% não solicita tiles em resolução total
**AC:** No zoom afastado, o `TileSource` recebe pedidos de níveis menores.
**Arquivos:** `core/render-engine/src/viewport.rs`
**Verificação:** `cargo test -p render-engine`

### T-011 — Regiões sujas e cache de grupo
**Requisito:** FR-007
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-007, T-010
**Checklist:**
- [ ] `DirtyTracker` por nó (versão) e por região (retângulos acumulados)
- [ ] Cache de textura por grupo isolado, invalidado pela região suja dos filhos
- [ ] Teste: um traço pequeno recompõe só a região suja
**AC:** Um quadro com uma região de 128×128 suja recompõe apenas essa região.
**Arquivos:** `core/render-engine/src/dirty.rs`
**Verificação:** `cargo test -p render-engine`

### T-012 — Passe final com transformação de exibição
**Requisito:** FR-008
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-004, SPEC-015 T-006
**Checklist:**
- [ ] Passe final que aplica o `DisplayTransform` como uniform
- [ ] Teste: transformação sRGB para sRGB é identidade; P3 para sRGB coincide com a referência
**AC:** A saída na tela usa a transformação do perfil do monitor; sem perfil, usa sRGB.
**Arquivos:** `core/render-engine/src/present.rs`
**Verificação:** `cargo test -p render-engine`

### T-013 — Ritmo de quadros e recuperação de dispositivo
**Requisito:** FR-010, FR-011
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-011
**Checklist:**
- [ ] Laço de quadros guiado pelo vsync; nenhum quadro quando nada está sujo
- [ ] Detectar device lost e recriar recursos a partir da árvore e do `TileSource`
- [ ] Teste: simular device lost e confirmar que o documento volta a ser desenhado
**AC:** Após device lost simulado, o próximo quadro é desenhado sem perda de dados.
**Arquivos:** `core/render-engine/src/pacing.rs`
**Verificação:** `cargo test -p render-engine`

### T-014 — Benchmarks e tolerância entre GPUs
**Requisito:** NFR-001, NFR-002, NFR-003, NFR-004
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-011, T-012, Spike (a) concluído
**Checklist:**
- [ ] Benchmark de pan, zoom e pintura em R-A; registrar p95 do frame time
- [ ] Benchmark com região suja pequena (custo ≤ 25% do quadro completo)
- [ ] Suíte de golden images rodando em duas GPUs de teste e relatório da diferença máxima
- [ ] Registrar o hardware usado (DEC-004)
**AC:** p95 ≤ 16,6 ms em R-A no desktop de referência; diferença entre GPUs ≤ 2/255.
**Arquivos:** `core/render-engine/benches/frame.rs`
**Verificação:** `cargo bench -p render-engine`

## 4. Ordem de execução

```
T-001 ── T-002 ── T-003 ──┬─ T-004 ──┬─ T-005 ── T-006
                          │          ├─ T-009
                          │          └─ T-012
                          └─ T-010
T-005 ── T-007 ── T-008
T-007 + T-010 ── T-011 ── T-013
T-011 + T-012 ── T-014
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| wgpu não atinge o frame time | T-014 | Spike (a) antes; plano B da ADR-002 |
| Diferenças entre GPUs nos modos não separáveis | T-006, T-014 | Referência em CPU e tolerância |
| Formato intermediário para 16 bits (Q-001) | T-005 | Decidir antes do design:approved |
| Muitos grupos aninhados | T-007 | Alvos do tamanho da região; limite de profundidade |
