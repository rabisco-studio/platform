# SPEC-011: Texto vetorial editável

**Status:** requirements:draft
**Área:** core
**Release:** R1
**Rigor:** spec-first
**Tags:** perf
**ADRs:** ADR-006, ADR-016
**Depende de:** SPEC-009 (caminhos e tesselação); SPEC-001 (tipos vetoriais); SPEC-003 (operações); SPEC-004 (render)
**Requisitos globais:** RF-04.8

---

## 1. Overview

Esta spec define o texto vetorial editável: objetos de texto com fonte, tamanho, estilo, cor, alinhamento e espaçamento, edição com cursor, fontes embutidas no documento e conversão em contornos. O texto é desenhado como contornos de glifos pelo mesmo caminho vetorial. A tipografia avançada (OpenType, texto em caminho, variáveis) é da SPEC-035, no R5.

## 2. Goals

- Criar e editar texto em um ponto ou em uma caixa.
- Aplicar estilos de fonte e de parágrafo básicos.
- Garantir que o documento seja aberto com o mesmo texto em outros dispositivos.
- Converter texto em caminho quando o usuário quiser.

## 3. Non-Goals

- Sem recursos OpenType avançados, texto em caminho e fontes variáveis: SPEC-035.
- Sem texto bidirecional e escritas complexas além do suporte básico: RNF-08.4 (SPEC-037).
- Sem correção ortográfica.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop | Fontes do sistema e fontes embutidas | Desktop e notebook de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Escrever e estilizar
**Como** designer, **quero** digitar texto e escolher fonte, tamanho e cor, **para** compor peças gráficas.
- **AC-001 [BEH]:** O texto digitado aparece na posição do cursor e aceita estilos por trecho.

### US-002 — Abrir em outro computador
**Como** designer, **quero** que o texto continue igual em outro computador, **para** compartilhar o arquivo.
- **AC-002 [BEH]:** O documento aberto sem a fonte instalada mostra o texto com a fonte embutida, ou avisa e usa uma fonte de reserva.

## 6. Requisitos Funcionais

### FR-001 (Should) [BEH]
**Cobre:** RF-04.8
O SISTEMA DEVERIA criar objetos de texto em um ponto (sem largura fixa) e em uma caixa (com quebra de linha), com edição por cursor, seleção e digitação.

### FR-002 (Should) [BEH]
**Cobre:** RF-04.8
O SISTEMA DEVERIA aplicar família, tamanho, peso, estilo, cor, alinhamento, espaçamento entre linhas e entre letras, por trecho de texto.

### FR-003 (Should) [BEH]
**Cobre:** RF-04.8
O SISTEMA DEVERIA desenhar o texto como contornos de glifos pela `VectorDrawList` da SPEC-004, com cache de glifos.

### FR-004 (Should) [BEH]
**Cobre:** RF-04.8
O SISTEMA DEVERIA embutir no documento as fontes usadas quando a licença da fonte permitir, e, quando faltar uma fonte, avisar o usuário e usar uma fonte de reserva sem perder o texto.

### FR-005 (Should) [BEH]
**Cobre:** RF-04.8
O SISTEMA DEVERIA converter um objeto de texto em caminhos vetoriais editáveis, como operação desfazível.

### FR-006 (Could) [BEH]
**Cobre:** RF-04.8
O SISTEMA PODE listar as fontes instaladas no sistema para escolha na interface.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RF-04.8
Digitar em um bloco de 1.000 caracteres DEVE atualizar a tela dentro do frame time alvo (p95 ≤ 16,6 ms).

## 8. Restrições

- A biblioteca de layout de texto (cosmic-text) só entra após verificação de licença e de compilação para WASM e iOS (tech-stack, regra 3).
- Fontes embutidas respeitam a licença de cada fonte; sem permissão de incorporação, a fonte não é gravada no arquivo.
- O core não depende de APIs de UI (P-01); a enumeração de fontes fica atrás de uma interface.

## 9. Decisões de Produto

- **D-001:** O texto é um objeto vetorial editável, não uma imagem.
- **D-002:** O R1 cobre texto horizontal em escritas latinas com layout básico.
- **D-003:** Conversão em contornos é explícita e perde a editabilidade.

## 10. Implementation FAQ

- **Q-001 (aberta):** Como o texto é representado na cena? A SPEC-001 FR-006 lista as formas `path`, `rect`, `ellipse` e `polygon`, sem texto. Duas opções: (a) novo tipo de forma `text` no contrato `scene.json` (Change Request antes do formato v1.0.0), preservando a editabilidade; (b) converter o texto em caminhos desde a criação, o que perde a edição. **Recomendação:** (a). **Impacto:** SPEC-001 FR-006, SPEC-002 (assets de fonte), SPEC-013 (SVG). **Quem responde:** arquiteto de core. Bloqueia `requirements:approved`.
- **Q-002:** Texto com fonte ausente no sistema? **R:** Usa a fonte embutida, ou a de reserva com aviso (FR-004).

## 11. Métricas de Sucesso

- Texto idêntico ao reabrir em máquina sem a fonte instalada, quando a fonte está embutida.
- Golden images de texto dentro de 2/255 em escalas diferentes.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Licença de incorporação de fontes | Média | Alto | Verificar as flags de licença; avisar o usuário |
| Biblioteca de layout inadequada para WASM e iOS | Média | Médio | Avaliar antes; interface própria |
| Contrato sem tipo de texto (Q-001) | Alta | Alto | Change Request antes do v1.0.0 |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Texto em ponto | Clique e digite | Linha sem largura fixa |
| Texto em caixa | Arrastar e digitar | Quebra de linha na largura da caixa |
| Fonte ausente | Abrir sem a fonte e sem embutir | Aviso e fonte de reserva |
