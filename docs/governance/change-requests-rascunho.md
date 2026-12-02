# Change Requests — rascunhos (2026-12-02)

**Versão:** 0.1
**Data:** 2026-12-02
**Status:** Rascunho para aprovação
**Dono:** PMO

Rascunhos das Change Requests que decorrem das respostas do PO em 2026-12-02 ([DEC-018](decision-log.md)). **Nenhuma foi aberta no GitHub.** Cada bloco usa os campos do formulário `.github/ISSUE_TEMPLATE/change-request.yml`, para ser copiado quando o PO decidir abri-la. Todas são classe **C3** (contrato ou arquitetura), que aprova o arquiteto e os líderes técnicos afetados e reabre o gate das specs dependentes ([change-control.md](change-control.md)). Hoje as 37 specs estão em `requirements:draft`, então nenhum gate precisa ser reaberto: o custo de fazer as mudanças agora é mínimo.

## CR-A — Tiles de 16 bits em todas as plataformas

**Documento(s) afetado(s):** `contracts/document-format/scene.json` (semântica de `bit_depth`); contrato de tile a criar (`contracts/document-format/tile.json`); SPEC-001 (FR-004, FR-005, design 3.3); SPEC-002 (DDL e leitura de tiles); SPEC-006 (orçamentos em bytes); SPEC-015 (D-003); ADR-007; ADR-013.

**Classe da mudança:** C3.

**Motivo:** o spike (d) mostrou que o alfa pré-multiplicado em 8 bits altera 22,1% dos pixels da imagem de teste na importação e exportação. O PO decidiu (DEC-018) garantir a ida e volta idêntica, aceitando o dobro de memória.

**Mudança proposta:** (1) tiles armazenados em 16 bits por canal, RGBA, alfa pré-multiplicado, em todas as plataformas (512 KiB por tile); (2) `bit_depth` do documento (8 ou 16) passa a descrever a profundidade nominal de exibição e exportação; (3) criar `tile.json` descrevendo o tile de 16 bits; (4) revisar a hipótese de 8 bits em mobile e web da ADR-013.

**Condição de aprovação (2026-12-02, após o spike (a)):** aprovar somente depois que a SPEC-006 demonstrar que R-A cabe por remoção de tiles; o spike (a) mediu falha de memória em Vulkan com 30 camadas cheias em 16 bits numa GPU integrada, e o plano alternativo é um modo de trabalho em 8 bits com aviso, que só vale com decisão do PO.

**Impacto:** memória de R-A cheio passa de 1.920 MiB para 3.840 MiB (spike (d)), o que torna a meta de 1,5 GB (RNF-01.6) dependente da remoção de tiles e do cache de grupo; tablets e web ficam mais apertados (SPEC-026, SPEC-027); a DEC-004 e o spike (a) passam a validar esse custo. Sem arquivos `.rbsc` existentes, não há migração.

## CR-B — Forma de texto na cena

**Documento(s) afetado(s):** `contracts/document-format/scene.json`; SPEC-001 (FR-006); SPEC-011; SPEC-035; SPEC-013 (SVG); SPEC-002 (fontes em `assets`).

**Classe da mudança:** C3.

**Motivo:** o contrato lista as formas `path`, `rect`, `ellipse` e `polygon`, sem texto. O PO decidiu (DEC-018) que o texto deve continuar editável depois de salvar e reabrir.

**Mudança proposta:** novo tipo de forma `text` com trechos (`runs`: texto, fonte, tamanho, cor, espaçamento), quadro de texto (ponto ou caixa), e referência a fontes por hash em `assets`; atributos de tipografia avançada (SPEC-035) ficam como campos opcionais do trecho.

**Impacto:** SPEC-011 passa a ter contrato definido; a importação de SVG pode preservar texto; a licença de incorporação de fontes precisa ser verificada ao gravar fontes no arquivo.

## CR-C — Envelope de operação: referências de blobs, ordem do servidor e autoria

**Documento(s) afetado(s):** `contracts/document-format/operation.json`; SPEC-003; SPEC-021; SPEC-024; `contracts/conformance/operations`.

**Classe da mudança:** C3.

**Motivo:** o servidor deve ordenar e distribuir operações sem interpretar a carga (P-05). O PO decidiu (DEC-018) ajustar o contrato agora.

**Mudança proposta:** acrescentar ao envelope (1) `blob_refs`: lista de hashes de blobs referenciados, para o servidor verificar a existência sem interpretar a carga; (2) `server_seq`: número de ordem por documento atribuído pelo servidor na confirmação; (3) campos de autoria (usuário e dispositivo) para a SPEC-024.

**Impacto:** vetores de conformidade em Rust e Java precisam cobrir os novos campos; a SPEC-003 recebe os campos como parte do DTO `OpRecord` em `core-domain`.

## CRs futuras (identificadas, ainda não decididas)

- **Camada de ajuste na árvore** (SPEC-033): novo tipo de nó `AdjustmentLayer` em `scene.json`; só faz sentido se a SPEC-033 for adiante.
- **Parâmetros de pincel** (SPEC-017 e SPEC-032): possíveis campos de intensidade, amostragem e umidade em `contracts/brush-definition/brush.json`.
- **Matriz de fidelidade** (SPEC-013 e SPEC-030): novo documento de contrato de produto; entra pelo fluxo normal de design.
