# SPEC-004: Render de camadas raster e vetor no mesmo canvas — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O `render-engine` percorre a árvore (SPEC-001), monta uma lista de desenho (draw list) e a executa em passes de GPU sobre wgpu. Tiles raster entram como texturas por uma interface `TileSource`; vetores entram como malhas de triângulos com pintura. Grupos isolados compõem em alvos intermediários, e um rastreador de regiões sujas evita redesenhar o que não mudou. O último passe aplica a transformação de exibição (SPEC-015).

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | `GpuContext` com seleção de backend e modo headless | `render-engine::gpu` | TD-001 |
| FR-002 | Travessia DFS da árvore para uma `DrawList` ordenada, com transformação acumulada | `render-engine::draw_list` | TD-002 |
| FR-003 | Shaders WGSL: modos separáveis e não separáveis, mais `DestinationIn` e `DestinationOut` | `render-engine::blend` | TD-003 |
| FR-004 | Passe de grupo isolado em textura intermediária; `PassThrough` sem passe extra | `render-engine::group` | TD-004 |
| FR-005 | Máscara como textura de cobertura (raster ou rasterizada do vetor); clipping por stencil ou por máscara | `render-engine::mask` | TD-005 |
| FR-006 | `Viewport` com matriz de visão; seleção de tiles visíveis; mipmaps de tile no zoom afastado | `render-engine::viewport` | TD-006 |
| FR-007 | `DirtyTracker` por nó e por região; cache de textura por grupo | `render-engine::dirty` | TD-007 |
| FR-008 | Último passe aplica o `DisplayTransform` de `color-engine` | `render-engine::present` | TD-008 |
| FR-009 | `render_offscreen(region) -> Vec<u8>` com leitura de volta | `render-engine::offscreen` | TD-009 |
| FR-010 | Laço de quadros guiado pelo vsync da plataforma; sem quadro quando nada está sujo | `render-engine::pacing` | TD-010 |
| FR-011 | Detecção de device lost e recriação de recursos a partir de `TileSource` e da árvore | `render-engine::gpu` | TD-010 |
| NFR-001 | Benchmark de pan, zoom e pintura em R-A | `render-engine` (`benches/`) | — |
| NFR-002 | Mesmo benchmark no tablet de referência (R4) | `render-engine` | — |
| NFR-003 | Golden images comparadas com a referência em CPU em duas GPUs | `render-engine` (`tests/`) | TD-009 |
| NFR-004 | Benchmark com região suja pequena | `render-engine` (`benches/`) | TD-007 |

## 3. Arquitetura

```
SceneGraph (scene-engine)      TileSource (trait; implementada por raster-engine, SPEC-006)
        │                                   │
        ▼                                   ▼
   DrawList ───► Passes de GPU (wgpu) ◄── texturas de tile (cache de GPU)
 (nós visíveis,   ├─ tiles raster
  transformação,  ├─ malhas vetoriais (VectorDrawList do vector-engine)
  máscaras)       ├─ grupos isolados (alvos intermediários)
                  └─ passe final: DisplayTransform ─► tela ou buffer fora da tela
```

Pontos de integração:
- `brush-engine` (SPEC-005) usa o mesmo `GpuContext` para os shaders de dabs.
- `document-engine` orquestra o laço de quadros e entrega a árvore e o `TileSource`.
- `file-engine` não é usado pelo render.

## 4. Modelo de dados

```rust
pub struct GpuContext { instance: wgpu::Instance, device: wgpu::Device, queue: wgpu::Queue, /* … */ }

pub trait TileSource {
    fn tile(&self, layer: NodeId, col: u32, row: u32, lod: u8) -> Option<TileHandle>;
}

pub struct DrawItem { node: NodeId, kind: DrawKind, transform: Affine, opacity: f32, blend: BlendMode, mask: Option<MaskRef> }
pub enum DrawKind { RasterTiles, VectorMesh, EmbeddedImage, GroupBegin, GroupEnd }
```

A `VectorDrawList` (triângulos, cor ou gradiente, transformação) é definida em `core-domain` como DTO, para o `render-engine` não depender dos detalhes do `vector-engine`.

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| — | — | Nenhum contrato público é alterado. A `VectorDrawList` e o `TileSource` são interfaces internas do core. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `render-engine` | `gpu`, `draw_list`, `blend`, `group`, `mask`, `viewport`, `dirty`, `present`, `offscreen`, `pacing` | Novo |
| `core-domain` | `VectorDrawList` e `TileHandle` | Alterado |
| `color-engine` | `DisplayTransform` (consumo) | — |

## 7. Compatibilidade e migração

Não há formato nem protocolo persistido nesta spec. Nada a migrar.

## 8. Decisões técnicas

### TD-001 — wgpu com versão fixada
`GpuContext` encapsula o wgpu; o restante do crate não usa tipos do wgpu na API pública, para limitar o impacto de quebras de versão.

### TD-002 — Lista de desenho
A árvore é convertida em uma `DrawList` linear por quadro (ou incremental). Isso desacopla a travessia da execução e facilita o rastreamento de regiões sujas.

### TD-003 — Mesclagem em shader
Modos separáveis por fórmula de canal; modos não separáveis (Hue, Saturation, Color, Luminosity) por funções de luminância e saturação do W3C. Entrada e saída no espaço de mesclagem do documento.

### TD-004 — Isolamento de grupo
Grupos isolados em textura intermediária com o tamanho da região suja ou visível, não do documento inteiro.

### TD-005 — Máscaras
Máscara como textura de cobertura de um canal; máscara vetorial rasterizada para essa textura. Clipping path vetorial usa a mesma textura.

### TD-006 — Visão e níveis de detalhe
Mipmaps de tile gerados sob demanda e invalidados com o tile; o nível é escolhido pela escala da visão.

### TD-007 — Regiões sujas
Cada nó guarda um número de versão; o `DirtyTracker` acumula retângulos. Grupos isolados têm cache de textura invalidado pela região suja dos filhos.

### TD-008 — Exibição
O `DisplayTransform` entra como uniform no passe final (SPEC-015 FR-006).

### TD-009 — Determinismo
O render fora da tela usa a mesma sequência de passes do render de tela, com ordem de operações fixa, para ser reproduzível em uma mesma GPU. A comparação entre GPUs usa tolerância, não igualdade.

### TD-010 — Ritmo e recuperação
O laço de quadros pede um novo quadro só quando há região suja. Em device lost, os recursos são recriados a partir da árvore e do `TileSource`.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Formato intermediário para 16 bits (Q-001) | Recomendação: `Rgba16Float` na exibição e referência em CPU na exportação |
| Passes demais com muitos grupos aninhados | Limite de profundidade de 64 níveis (SPEC-001 Q-001) e medição no spike (a) |
| Diferenças entre GPUs em modos não separáveis | Tolerância declarada e referência em CPU |
