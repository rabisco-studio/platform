# SPEC-032: Editor de pincéis e mistura úmida

**Status:** requirements:draft
**Área:** core
**Release:** R5
**Rigor:** spec-first
**Tags:** perf
**ADRs:** ADR-015, ADR-013, ADR-002
**Depende de:** SPEC-005 (motor de traço e definição de pincel); SPEC-017 (mistura básica); SPEC-004 (GPU); SPEC-016 (interface)
**Requisitos globais:** RF-03.3

---

## 1. Overview

Esta spec define o editor de pincéis e a mistura úmida (R5). O editor permite criar e ajustar pincéis personalizados sobre o contrato `brush.json` com prévia ao vivo; a mistura úmida simula água e pigmento sobre o canvas em GPU. Pincéis podem ser exportados e importados como pacotes. Não há editor visual de pincéis antes do R5 (product.md).

## 2. Goals

- Permitir criar pincéis personalizados sem código.
- Oferecer prévia imediata do traço com os parâmetros editados.
- Simular mistura úmida de forma controlável.
- Compartilhar pincéis por pacotes.

## 3. Non-Goals

- Sem loja de pincéis.
- Sem simulação física completa de fluidos.
- Sem programação de pincéis por script (plugins: SPEC-029).

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop (Windows, macOS; Linux melhor esforço) | Recurso do editor desktop | Desktop e notebook de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Criar meu pincel
**Como** ilustradora, **quero** ajustar espaçamento, dinâmica e textura e salvar meu pincel, **para** pintar com meu estilo.
- **AC-001 [BEH]:** Cada alteração aparece na prévia do traço imediatamente.

### US-002 — Pintar com aquarela
**Como** artista, **quero** misturar tintas úmidas, **para** obter transições de aquarela.
- **AC-002 [BEH]:** Tintas úmidas se espalham e se misturam por alguns instantes antes de secar.

## 6. Requisitos Funcionais

### FR-001 (Could) [BEH]
**Cobre:** RF-03.3
O SISTEMA PODE oferecer um editor de pincéis que edite os parâmetros do contrato `brush.json` (ponta, espaçamento, dispersão, dinâmicas, textura, modo de mistura), com validação pelo schema.

### FR-002 (Could) [BEH]
**Cobre:** RF-03.3
O SISTEMA PODE exibir uma prévia ao vivo do traço com os parâmetros editados, usando o mesmo motor de traço do desenho.

### FR-003 (Could) [BEH]
**Cobre:** RF-03.3
O SISTEMA PODE importar texturas e pontas de imagem para pincéis, convertendo-as ao formato interno.

### FR-004 (Could) [BEH]
**Cobre:** RF-03.3
O SISTEMA PODE simular mistura úmida (difusão de água e de pigmento) como modo do pincel, em GPU, com controle de umidade e tempo de secagem.

### FR-005 (Could) [BEH]
**Cobre:** RF-03.3
O SISTEMA PODE salvar pincéis em uma biblioteca do usuário e exportar e importar pacotes de pincéis com integridade verificada.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RF-03.3
A mistura úmida DEVE manter frame time p95 ≤ 16,6 ms em R-A no desktop de referência, na simulação de uma região de 1024×1024.

### NFR-002 [PERF]
**Cobre:** RF-03.3
A prévia do editor DEVE atualizar em ≤ 100 ms após cada alteração de parâmetro.

## 8. Restrições

- A definição de pincel é o contrato `contracts/brush-definition/brush.json`; parâmetros novos exigem Change Request (P-06).
- A mistura úmida opera no espaço de mesclagem do documento (P-08).
- Estado de simulação é transitório; o resultado seco vira tiles (P-04).

## 9. Decisões de Produto

- **D-001:** Editor de pincéis e mistura úmida são Could do R5.
- **D-002:** A mistura úmida só altera os tiles ao secar ou ser fixada.

## 10. Implementation FAQ

- **Q-001:** A simulação úmida é desfazível? **R:** Sim, como qualquer traço: o resultado final é gravado como operação.
- **Q-002:** O pincel personalizado é sincronizado? **R:** Entra como asset do usuário quando houver sincronização de bibliotecas; a decisão é do design.

## 11. Métricas de Sucesso

- Pincéis exportados e reimportados são idênticos (hash).
- Mistura úmida dentro do frame time.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Simulação cara em GPU | Média | Médio | Limitar à região ativa e à resolução |
| Parâmetros fora do contrato | Média | Baixo | Change Request |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Aquarela | Dois traços úmidos adjacentes | Cores se misturam na borda |
| Pacote de pincéis | Exportar e importar | Hashes iguais |
