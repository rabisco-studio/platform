# SPEC-031: CMYK

**Status:** requirements:draft
**Área:** core
**Release:** R5
**Rigor:** anchored
**Tags:** format
**ADRs:** ADR-013, ADR-016
**Depende de:** SPEC-015 (perfis ICC e conversões); SPEC-013 (exportação e importação); SPEC-004 (exibição)
**Requisitos globais:** RF-02.3, RF-07.1

---

## 1. Overview

Esta spec define o suporte a CMYK no R5. O espaço de trabalho continua RGB (ADR-013); a entrega é a visualização de prova (soft proof) de um perfil CMYK, a exportação em CMYK (TIFF e PDF) com perfil ICC e a importação de imagens CMYK convertidas ao espaço de trabalho. O modo de documento nativamente CMYK está em pergunta aberta.

## 2. Goals

- Permitir ver como o trabalho ficará em um perfil CMYK de impressão.
- Exportar para impressão em CMYK com perfil e intenção de renderização.
- Importar imagens CMYK com conversão correta.

## 3. Non-Goals

- Sem edição em canais CMYK nativos, a menos que a Q-001 decida em contrário.
- Sem distribuição de perfis ICC protegidos por licença restritiva.
- Sem separação de cores com tintas especiais.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop (Windows, macOS; Linux melhor esforço) | Recurso do editor desktop | Desktop e notebook de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Preparar para impressão
**Como** designer, **quero** ver a prova de cor CMYK e exportar em CMYK, **para** enviar à gráfica.
- **AC-001 [BEH]:** A prova de cor mostra a aparência no perfil escolhido; fora do gamut fica sinalizado.

## 6. Requisitos Funcionais

### FR-001 (Should) [BEH]
**Cobre:** RF-02.3
O SISTEMA DEVERIA exibir a prova de cor (soft proof) do documento em um perfil CMYK escolhido, com intenção de renderização e compensação de ponto preto configuráveis.

### FR-002 (Should) [BEH]
**Cobre:** RF-02.3
O SISTEMA DEVERIA sinalizar na tela as cores fora do gamut do perfil CMYK de destino.

### FR-003 (Should) [BEH]
**Cobre:** RF-07.1
O SISTEMA DEVERIA exportar para TIFF (8 e 16 bits) em RGB e em CMYK, com o perfil ICC embutido.

### FR-004 (Should) [BEH]
**Cobre:** RF-07.1
O SISTEMA DEVERIA exportar PDF com saída em CMYK e perfil de saída, uma página por prancheta.

### FR-005 (Should) [BEH]
**Cobre:** RF-02.3
O SISTEMA DEVERIA importar imagens CMYK (TIFF e JPEG) convertendo-as ao espaço de trabalho, com relatório de importação.

### FR-006 (Should) [BEH]
**Cobre:** RF-02.3
O SISTEMA DEVERIA permitir ao usuário carregar perfis ICC de CMYK próprios e usar os perfis incluídos apenas se a licença permitir a redistribuição.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RF-02.3
A prova de cor DEVE manter frame time p95 ≤ 16,6 ms em R-A no desktop de referência.

### NFR-002 [BEH]
**Cobre:** RF-07.1
A conversão RGB para CMYK e de volta DEVE concordar com a referência do `lcms2` dentro de ΔE2000 ≤ 1 no gamut.

## 8. Restrições

- Sem copiar código GPL (tech-stack, regra 1).
- Perfis ICC têm licenças próprias: só se incluem os que permitem redistribuição.
- O documento continua em RGB (ADR-013), salvo decisão da Q-001.

## 9. Decisões de Produto

- **D-001:** No R5: prova de cor e exportação em CMYK; o modo de documento CMYK nativo não está no escopo, a menos que a Q-001 decida o contrário.

## 10. Implementation FAQ

- **Q-001 (aberta):** O R5 precisa de um documento nativamente CMYK (canais C, M, Y, K nos tiles)? Isso mudaria o formato de pixel e o formato `.rbsc` (SPEC-001, SPEC-002, SPEC-006, SPEC-015) e exigiria nova ADR. **Opções:** (a) prova de cor e exportação em CMYK a partir de um documento RGB; (b) documento CMYK nativo. **Recomendação:** (a). **Impacto:** formato, memória e todos os pincéis e filtros. **Quem responde:** PO e arquiteto de core. Bloqueia `requirements:approved`.

## 11. Métricas de Sucesso

- ΔE2000 ≤ 1 no gamut nos testes de conversão.
- Exportações CMYK com perfil embutido em 100% dos casos.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Expectativa de documento CMYK nativo | Alta | Alto | Q-001 respondida cedo e comunicada |
| Licença dos perfis ICC | Média | Médio | Perfis do usuário e inclusão só com licença permissiva |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Cor fora do gamut | Azul saturado em perfil de impressão | Sinalizada na prova |
| Exportar TIFF CMYK | Perfil FOGRA indicado pelo usuário | TIFF com o perfil embutido |
