# SPEC-013: Importação e exportação (PNG, JPEG, WebP, ORA, SVG, PDF)

**Status:** requirements:draft
**Área:** core
**Release:** R1
**Rigor:** anchored
**Tags:** format, contract
**ADRs:** ADR-016, ADR-013, ADR-007
**Depende de:** SPEC-001 e SPEC-002 (documento e assets); SPEC-004 (render fora da tela); SPEC-015 (conversão de cor); SPEC-009 e SPEC-010 (vetores); SPEC-012 (pranchetas)
**Requisitos globais:** RF-04.10, RF-07.1, RF-07.2, RF-07.3, RF-07.4, RF-07.5, RF-07.6

---

## 1. Overview

Esta spec define a importação e a exportação de arquivos: PNG, JPEG e WebP (raster), SVG (subconjunto), e, como Should, OpenRaster (ORA) e PDF (exportação). Cada importação gera um relatório que diz o que foi preservado, aproximado ou descartado: nenhuma perda silenciosa (ADR-016). Uma matriz de fidelidade publicada define o escopo de cada formato.

## 2. Goals

- Importar imagens e SVG para dentro do documento sem perda silenciosa.
- Exportar documento, pranchetas e elementos individuais nos formatos do R1.
- Controlar resolução e qualidade da exportação.
- Executar importação e exportação sem travar a edição.

## 3. Non-Goals

- Sem importação de PSD e de PDF: R5 (SPEC-030).
- Sem TIFF e CMYK: R5 (SPEC-031).
- Sem exportação para a nuvem ou compartilhamento: R2 e R3.
- Sem o formato nativo `.rbsc` e seu bundle: SPEC-002.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop | Importar e exportar por diálogos de arquivo e por arrastar e soltar | Desktop e notebook de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Importar uma imagem
**Como** ilustradora, **quero** importar uma foto ou um PNG, **para** pintar sobre ela.
- **AC-001 [BEH]:** A imagem vira uma camada raster com cores convertidas para o espaço do documento e o relatório lista as suposições.

### US-002 — Exportar para publicar
**Como** designer, **quero** exportar uma prancheta em PNG, JPEG ou WebP com a resolução e a qualidade que escolhi.
- **AC-002 [BEH]:** O arquivo exportado tem as dimensões e a qualidade escolhidas e o perfil de cor embutido.

### US-003 — Trocar vetores
**Como** designer, **quero** exportar e importar SVG, **para** trabalhar com outras ferramentas.
- **AC-003 [BEH]:** O que o subconjunto SVG não suporta aparece no relatório, nunca some em silêncio.

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RF-07.3
O SISTEMA DEVE importar PNG, JPEG e WebP como camada raster, respeitando perfil de cor (SPEC-015 FR-004), orientação EXIF e canal alfa, com limite configurável de tamanho.

### FR-002 (Must) [BEH]
**Cobre:** RF-07.1, RF-07.5, RF-07.6
O SISTEMA DEVE exportar o documento, uma prancheta, um nó ou uma seleção de nós em PNG, JPEG e WebP, com escala (dimensões e DPI) e qualidade configuráveis e o perfil de destino embutido.

### FR-003 (Must) [BEH]
**Cobre:** RF-07.2, RF-04.10
O SISTEMA DEVE exportar camadas vetoriais como SVG (caminhos, formas, preenchimentos, contornos, grupos e transformações), incorporando camadas raster como imagens quando existirem.

### FR-004 (Must) [BEH]
**Cobre:** RF-07.3, RF-07.4
O SISTEMA DEVE gerar, em toda importação, um relatório que lista o que foi preservado, aproximado e descartado, e DEVE exibi-lo ao usuário; nenhuma perda pode ser silenciosa.

### FR-005 (Should) [BEH]
**Cobre:** RF-07.4, RF-04.10
O SISTEMA DEVERIA importar um subconjunto de SVG (caminhos, formas básicas, grupos, transformações, preenchimentos e contornos sólidos e gradientes); o que não for suportado DEVE constar no relatório de importação.

### FR-006 (Should) [BEH]
**Cobre:** RF-07.2
O SISTEMA DEVERIA importar e exportar OpenRaster (ORA), com camadas, ordem, opacidade e modos de mesclagem, validando o mapeamento dos modos contra a especificação vigente.

### FR-007 (Should) [BEH]
**Cobre:** RF-07.2
O SISTEMA DEVERIA exportar PDF com conteúdo vetorial preservado e raster incorporado, uma página por prancheta.

### FR-008 (Must) [BEH]
**Cobre:** RF-07.5
O SISTEMA DEVE executar importações e exportações em segundo plano, com progresso e cancelamento, sem bloquear a edição, e NÃO DEVE alterar o documento aberto ao exportar.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RF-07.1
A exportação de R-A (4096×4096, 30 camadas) em PNG DEVE completar em ≤ 10 s no desktop de referência (hipótese).

### NFR-002 [PERF]
**Cobre:** RF-07.3
A importação de um PNG de 4096×4096 DEVE completar em ≤ 2 s (hipótese).

## 8. Restrições

- Nenhum codec entra sem verificação de licença (tech-stack, regra 1).
- Importação e exportação são do `document-engine`; o `file-engine` só conhece `.rbsc` (SPEC-002).
- A matriz de fidelidade e o subconjunto de SVG são contratos de produto: mudanças passam por Change Request.
- O relatório de importação é obrigatório (ADR-016).

## 9. Decisões de Produto

- **D-001:** O R1 cobre PNG, JPEG, WebP, SVG; ORA e PDF (exportação) são Should.
- **D-002:** O subconjunto de SVG é o definido na matriz de fidelidade, publicada junto ao design.
- **D-003:** Exportar nunca altera o documento.

## 10. Implementation FAQ

- **Q-001:** O que acontece ao importar um SVG com texto? **R:** Se o contrato aceitar texto (SPEC-011 Q-001), o texto é preservado; senão, vai ao relatório como aproximado (convertido em caminhos) ou descartado.
- **Q-002:** Exportar em 16 bits? **R:** O R1 exporta 8 bits por canal; 16 bits ficam para o R5 junto com TIFF.

## 11. Métricas de Sucesso

- 100% das importações geram relatório.
- Ida e volta PNG sem edição preserva todo pixel com alfa maior que zero (SPEC-015 D-003).
- Golden images de exportação dentro de 2/255.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Fidelidade do SVG diverge entre ferramentas | Alta | Médio | Subconjunto declarado e relatório de importação |
| Licença dos codecs | Média | Alto | Verificação no CI |
| Imagens enormes esgotam a memória | Média | Alto | Limite configurável e decodificação por faixas |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| PNG sRGB sem perfil | Importar | Camada raster; relatório: perfil assumido sRGB |
| SVG com filtro | Importar | Filtro descartado; relatório o lista |
| Prancheta em JPEG | Escala 2x, qualidade 85 | Imagem com o dobro das dimensões e perfil embutido |
