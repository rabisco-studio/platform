# SPEC-034: Vetorização de raster

**Status:** requirements:draft
**Área:** core
**Release:** R5
**Rigor:** spec-first
**Tags:** perf
**ADRs:** ADR-016, ADR-006
**Depende de:** SPEC-009 (caminhos e preenchimentos); SPEC-013 (decodificação de imagens); SPEC-012 (conversão entre vetor e raster)
**Requisitos globais:** RF-05.7

---

## 1. Overview

Esta spec define a vetorização de raster: converter uma camada ou uma imagem em caminhos vetoriais por rastreamento de contornos, com modos em preto e branco, tons de cinza e cor, e parâmetros de detalhe e de suavização. O resultado é uma camada vetorial editável (SPEC-009). A conversão contrária (vetor para raster) é da SPEC-012.

## 2. Goals

- Transformar desenhos de linha e logotipos em vetores editáveis.
- Controlar o equilíbrio entre fidelidade e simplicidade.
- Oferecer prévia antes de confirmar.

## 3. Non-Goals

- Sem vetorização por IA.
- Sem reconstrução de fotos realistas como vetores.
- Sem uso de bibliotecas GPL (ver restrições).

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop (Windows, macOS; Linux melhor esforço) | Recurso do editor desktop | Desktop e notebook de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Vetorizar um desenho
**Como** designer, **quero** transformar um desenho em vetor, **para** escalá-lo sem perda.
- **AC-001 [BEH]:** A prévia mostra o resultado e os parâmetros ajustam o nível de detalhe antes de confirmar.

## 6. Requisitos Funcionais

### FR-001 (Could) [BEH]
**Cobre:** RF-05.7
O SISTEMA PODE vetorizar uma camada raster ou uma seleção em caminhos Bézier, com modos preto e branco, tons de cinza e cor (limite de cores).

### FR-002 (Could) [BEH]
**Cobre:** RF-05.7
O SISTEMA PODE ajustar a vetorização por parâmetros (limiar, detalhe, suavização, remoção de ruído, número de cores) com prévia antes de confirmar.

### FR-003 (Could) [BEH]
**Cobre:** RF-05.7
O SISTEMA PODE ajustar curvas ao contorno com um erro máximo configurável, produzindo o menor número de pontos que respeite o erro.

### FR-004 (Could) [BEH]
**Cobre:** RF-05.7
O SISTEMA PODE entregar o resultado como uma camada vetorial editável (SPEC-009), em uma operação desfazível, sem alterar a camada raster de origem.

### FR-005 (Could) [BEH]
**Cobre:** RF-05.7
O SISTEMA PODE executar a vetorização em segundo plano, com progresso e cancelamento.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RF-05.7
A vetorização de uma imagem de 2048×2048 em preto e branco DEVE completar em ≤ 10 s no desktop de referência (hipótese).

## 8. Restrições

- A tech-stack proíbe código GPL em núcleo proprietário: algoritmos de rastreamento com licença GPL (por exemplo, a implementação do Potrace) NÃO PODEM ser copiados ou ligados; a implementação é própria ou usa biblioteca de licença compatível, verificada.
- O resultado é um caminho comum da SPEC-009; não há novo tipo de nó.

## 9. Decisões de Produto

- **D-001:** A origem raster permanece intacta.
- **D-002:** O resultado é uma camada vetorial comum.
- **D-003:** Implementação própria ou biblioteca com licença compatível.

## 10. Implementation FAQ

- **Q-001:** O que acontece com imagens muito grandes? **R:** Processadas por regiões, com limite de tamanho e aviso.

## 11. Métricas de Sucesso

- Desenhos de linha vetorizados com erro dentro da tolerância configurada.
- Número de pontos proporcional ao detalhe pedido.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Licença dos algoritmos de rastreamento | Média | Alto | Implementação própria ou licença verificada |
| Resultados ruins em imagens com ruído | Alta | Baixo | Remoção de ruído e prévia |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Logo em preto e branco | Limiar 128 | Contornos limpos com poucos pontos |
| Cor com 8 cores | Ilustração plana | Um caminho preenchido por cor |
