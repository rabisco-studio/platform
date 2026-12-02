# SPEC-015: Pipeline de cor e perfis (ADR-013)

**Status:** requirements:draft
**Área:** core
**Release:** R1
**Rigor:** anchored
**Tags:** format, perf
**ADRs:** ADR-013, ADR-002, ADR-016
**Depende de:** SPEC-001 (`DocumentMeta`: perfil, profundidade e espaço de mesclagem); Spike (d) (biblioteca de cor e profundidade)
**Requisitos globais:** RF-02.3, RNF-03.4

---

## 1. Overview

Esta spec define como o Rabisco entende cor: o espaço de trabalho de cada documento (perfil ICC), a profundidade por canal, o alfa pré-multiplicado, o espaço em que as mesclagens acontecem e as conversões nas bordas (importação, exibição e exportação). Ela entrega o crate `color-engine`, usado pelos pincéis (SPEC-005), pelo render (SPEC-004) e pela importação e exportação (SPEC-013). O formato de pixel precisa estar fechado antes dos pincéis e dos filtros; por isso esta spec está na Fase 1.

## 2. Goals

- Todo documento declara um espaço de trabalho (sRGB por padrão; Display P3 como opção) com perfil ICC embutido.
- Pixels raster em RGBA com alfa pré-multiplicado, 8 ou 16 bits por canal, conforme o documento.
- Conversões de cor corretas e previsíveis na importação, na exibição e na exportação.
- Uma abstração de biblioteca de cor que compile para todos os alvos (desktop, iOS, Android, WASM).

## 3. Non-Goals

- Sem CMYK nem prova de cor: Fase 8 (SPEC-031).
- Sem UI de seleção de perfil: a tela é da SPEC-016; esta spec entrega só a API.
- Sem pipeline de HDR nem cor de 32 bits em ponto flutuante.
- Sem a mistura de tinta (borrar e smudge): SPEC-017.
- Sem o shader de exibição em si: ele pertence ao `render-engine` (SPEC-004); esta spec fornece os parâmetros da transformação.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop (Windows, macOS; Linux em melhor esforço) | 16 bits por canal permitido (hipótese: padrão do desktop) | Desktop e notebook de referência (DEC-004, aberta) |
| Tablets (R4) | 8 ou 16 bits conforme a medição de memória | Tablet de referência (DEC-004, aberta) |
| Web e smartphones (R4) | Hipótese: 8 bits; o formato aceita 16 | A definir após o spike (a) |

## 5. User Stories

### US-001 — Escolher o espaço de trabalho
**Como** ilustradora, **quero** criar o documento em sRGB ou Display P3, **para** que as cores correspondam ao destino do meu trabalho.
- **AC-001 [BEH]:** O documento criado guarda o perfil ICC escolhido, a profundidade e o espaço de mesclagem, e os mantém ao ser fechado e reaberto.
- **AC-002 [BEH]:** Um documento sem perfil explícito usa sRGB.

### US-002 — Importar imagens sem surpresas
**Como** designer, **quero** importar uma imagem com perfil embutido, **para** que as cores apareçam como no original.
- **AC-003 [BEH]:** Uma imagem com perfil diferente do espaço de trabalho é convertida para ele; uma imagem sem perfil é tratada como sRGB e o relatório de importação informa isso.
- **AC-004 [BEH]:** Importar e exportar, sem edição, uma imagem sRGB para um documento sRGB preserva todo pixel com alfa maior que zero (ver D-003 e Q-001).

### US-003 — Exportar no perfil de destino
**Como** artista, **quero** exportar para sRGB ou outro perfil, **para** publicar em qualquer tela.
- **AC-005 [BEH]:** Display P3 exportado para sRGB tem ΔE2000 ≤ 1 para cores dentro do gamut de destino.
- **AC-006 [BEH]:** O arquivo exportado leva o perfil ICC de destino embutido.

### US-004 — Ver a cor correta na tela
**Como** artista, **quero** que o que vejo na tela seja a composição no meu espaço de trabalho convertida para o perfil do monitor, **para** confiar no que vejo.
- **AC-007 [VIS]:** Uma carta de cores de referência em Display P3 exibida em um monitor sRGB e em um monitor P3 mantém a diferença por canal dentro da tolerância de RNF-03.4 (≤ 2/255 entre GPUs, sem pincel).

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RF-02.3
O SISTEMA DEVE manter, para cada documento, um espaço de trabalho com perfil ICC embutido ou referenciado. Os valores suportados no R1 são sRGB (padrão) e Display P3.

### FR-002 (Must) [BEH]
**Cobre:** RF-02.3
O SISTEMA DEVE armazenar pixels raster em RGBA com alfa pré-multiplicado, com 8 ou 16 bits por canal conforme `bit_depth` do documento. A profundidade DEVE ser a mesma em todas as camadas de um documento.

### FR-003 (Must) [BEH]
**Cobre:** RF-02.3
O SISTEMA DEVE realizar mesclagem e composição no espaço declarado em `blend_space` (perceptual, padrão, ou linear) e nunca em outro espaço implícito (P-08).

### FR-004 (Must) [BEH]
**Cobre:** RF-02.3
QUANDO uma imagem for importada, O SISTEMA DEVE convertê-la para o espaço de trabalho do documento usando o perfil embutido; sem perfil, DEVE assumir sRGB e registrar a suposição no relatório de importação (ADR-016).

### FR-005 (Must) [BEH]
**Cobre:** RF-02.3
QUANDO o documento for exportado, O SISTEMA DEVE converter do espaço de trabalho para o perfil de destino escolhido e embutir esse perfil no arquivo, com ΔE2000 ≤ 1 para cores dentro do gamut de destino. A conversão de cores fora do gamut DEVE recortar de forma determinística.

### FR-006 (Must) [BEH]
**Cobre:** RF-02.3
O SISTEMA DEVE produzir, para um perfil de monitor dado, os parâmetros de uma transformação de exibição (matriz e curvas, ou LUT) que o `render-engine` aplica na composição final. Sem perfil de monitor disponível, DEVE assumir sRGB.

### FR-007 (Must) [CONF]
**Cobre:** RF-02.3
O SISTEMA DEVE acessar a biblioteca de cor por uma interface própria (`ColorTransformer`), de modo que a biblioteca possa ser trocada sem alterar chamadores. A implementação escolhida DEVE compilar para desktop, iOS, Android e WASM sem ferramentas de C não fornecidas pelo ambiente padrão do alvo.

### FR-008 (Should) [BEH]
**Cobre:** RF-02.3
O SISTEMA DEVERIA permitir mudar o perfil de um documento existente de duas formas distintas: **atribuir** (reinterpreta os números, sem converter pixels) e **converter** (preserva a aparência e recalcula os pixels). A conversão DEVE ser uma operação desfazível (SPEC-003).

### FR-009 (Should) [BEH]
**Cobre:** RF-02.3
O SISTEMA DEVERIA converter a profundidade de um documento entre 8 e 16 bits, informando quando a conversão for com perda.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RNF-03.4
A mesma composição em duas GPUs diferentes DEVE diferir em no máximo 2/255 por canal (sem pincel).

### NFR-002 [PERF]
**Cobre:** RNF-03.4
A conversão de um tile 256×256 entre espaços de cor DEVE caber no orçamento de importação e exportação: ≤ 2 ms por tile no desktop de referência (hipótese; confirmar após a DEC-004).

## 8. Restrições

- `color-engine` depende apenas de `core-domain` (docs/architecture/crates.toml; P-01).
- Nenhuma dependência de cor entra sem verificação de licença (regra 1 do tech-stack). Licenças verificadas no spike (d): moxcms (BSD-3-Clause ou Apache-2.0), lcms2 e Little CMS (MIT).
- CMYK está fora do R1.
- A decisão final da biblioteca e da profundidade em mobile depende da revisão do spike (d) e da ADR-013 aprovada.

## 9. Decisões de Produto

- **D-001:** Espaços de trabalho do R1: sRGB (padrão) e Display P3. Outros perfis ICC são aceitos na importação e na exportação, mas não como espaço de trabalho.
- **D-002:** Candidata principal à biblioteca: `moxcms` (Rust puro), por compilar para WASM, iOS e Android sem ferramentas extras no spike (d). `lcms2` permanece como alternativa no desktop. A escolha só vale após a aprovação da ADR-013.
- **D-003:** Hipótese de trabalho para o alfa: manter **pré-multiplicado** em todo pixel de tile (P-04, FR-005 da SPEC-001). O AC-1 da ADR-013 ("idêntico bit a bit") passa a valer **para todo pixel com alfa maior que zero em 16 bits, e para pixels opacos em 8 bits**; a cor sob alfa zero não é preservada. Para pixels semitransparentes em 8 bits há perda de arredondamento medida no spike (d): ver Q-001.
- **D-004:** Em 16 bits, a conversão P3 para sRGB deve usar o caminho de 16 bits (ou ponto flutuante), onde o spike (d) mediu ΔE2000 máximo de 0,05 (moxcms) e 0,92 (lcms2).
- **D-005:** O espaço de mesclagem padrão é **perceptual**. O espaço linear é opcional porque o spike (d) mediu custo de CPU cerca de 3× maior com 12 threads; o custo na GPU será medido no spike (a).

## 10. Implementation FAQ

- **Q-001 (aberta):** Como preservar a imagem importada sem perda quando o documento é 8 bits e a imagem tem pixels semitransparentes? O spike (d) mediu que 22,1% dos pixels da imagem de teste mudam. **Opções:** (a) armazenar o raster importado com alfa direto; (b) usar 16 bits internos também em mobile e web; (c) guardar os bytes originais em `assets` e reutilizá-los na exportação sem edição; (d) aceitar a perda de até 1/255 e declará-la no relatório de importação. **Recomendação:** combinar (c) e (d): preserva a exportação sem edição sem mudar o formato de pixel nem o custo de memória. **Impacto:** ADR-013 (critérios e profundidade) e, se a opção (a) ou (b) for escolhida, ADR-007 e SPEC-002. **Quem responde:** arquiteto de core, na revisão do spike (d). Bloqueia `requirements:approved`.
- **Q-002:** Qual perfil usar quando o sistema não informa o perfil do monitor? **R:** sRGB (FR-006).
- **Q-003:** O espaço de trabalho pode mudar depois de criado o documento? **R:** Sim, por atribuição ou conversão (FR-008); ambas são operações do histórico.
- **Q-004:** O 16 bits vale também para camadas vetoriais? **R:** Camadas vetoriais não armazenam pixels; elas são rasterizadas na composição na profundidade do documento.

## 11. Métricas de Sucesso

- 100% dos casos da suíte de cor passam: identidade sRGB para sRGB, P3 para sRGB com ΔE2000 ≤ 1 no gamut, ida e volta de PNG.
- 0 diferenças entre perfis ICC embutidos e relidos do `.rbsc`.
- Biblioteca de cor compila para os quatro alvos no CI (build verde).

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| 16 bits não cabe no tablet de referência | Média | Alto | Cache de composição por grupo; 8 bits em tablets após decisão (ADR-013) |
| Biblioteca de cor escolhida tem cauda de erro em 8 bits | Média | Médio | Usar 16 bits ou ponto flutuante na exportação; manter lcms2 como alternativa |
| Perda de arredondamento no alfa pré-multiplicado em 8 bits | Alta | Médio | Q-001: preservar bytes originais e declarar a perda |
| Custo da mesclagem linear | Média | Médio | Padrão perceptual; medir na GPU |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Importar PNG sRGB sem perfil | PNG sem chunk de cor | Tratado como sRGB; relatório registra a suposição |
| Importar JPEG Display P3 em documento sRGB | JPEG com perfil P3 | Convertido para sRGB, cores fora do gamut recortadas |
| Exportar P3 para sRGB | Cor `(0,0,1)` em P3 | Recortada ao gamut sRGB; ΔE2000 ≤ 1 para cores dentro do gamut |
| Perfil de monitor ausente | Sistema sem perfil | Transformação de exibição para sRGB |
| Reabrir documento | `.rbsc` com P3, 16 bits, linear | Perfil, profundidade e espaço de mesclagem idênticos |
