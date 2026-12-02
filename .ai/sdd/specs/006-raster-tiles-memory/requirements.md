# SPEC-006: Tiles e orçamento de memória

**Status:** requirements:draft
**Área:** core
**Release:** R1
**Rigor:** anchored
**Tags:** perf
**ADRs:** ADR-007, ADR-013, ADR-006
**Depende de:** SPEC-001 (tipos de tile e `TileStore`); SPEC-002 (leitura progressiva e commit atômico); SPEC-003 (histórico compartilha tiles); SPEC-015 (formato de pixel); Spike (c) (tile 256×256, BLAKE3 e zstd nível 3, DEC-007)
**Requisitos globais:** RNF-01.6

---

## 1. Overview

Esta spec define o ciclo de vida dos tiles na memória: como o raster é dividido em tiles de 256×256, como o conteúdo é identificado por hash, quanta memória o motor pode usar e o que acontece quando ela acaba. Sem esta spec, um documento R-A completo (até 1.920 MiB em 8 bits, 3.840 MiB em 16 bits, segundo o spike (d)) não cabe nos dispositivos de referência. O cache de leitura simples da SPEC-002 é substituído pela política completa definida aqui.

## 2. Goals

- Manter a memória de trabalho de R-A em ≤ 1,5 GB, com remoção de tiles sob pressão.
- Nunca perder um tile modificado: tile sujo não é removido antes de ser persistido (P-02).
- Pintar, navegar e desfazer sem recarregar do disco o que está em uso.
- Compartilhar tiles idênticos (por hash) entre camadas e entre estados do histórico.

## 3. Non-Goals

- Sem persistência em disco: o commit atômico e a leitura são da SPEC-002 (`file-engine`).
- Sem desenho: render e texturas de GPU são da SPEC-004; esta spec só contabiliza a memória de GPU em um orçamento compartilhado.
- Sem pincéis: SPEC-005.
- Sem cache em nuvem nem sincronização de tiles: Fase 5.
- Sem tamanho de tile adaptativo: o tile é 256×256 (SPEC-001 FR-005), salvo decisão do spike (c) antes da aprovação do formato.

## 4. Plataformas e dispositivos de referência

| Plataforma | Orçamento de cache (hipótese) | Dispositivo de referência |
|-----------|-------------------------------|--------------------------|
| Desktop (Windows, macOS, Linux) | 512 MiB de cache de leitura e total de trabalho ≤ 1,5 GB em R-A | Desktop e notebook de referência (DEC-004, aberta) |
| Tablets (R4) | 256 MiB | Tablet de referência (DEC-004, aberta) |
| Web e smartphones (R4) | 128 MiB | A definir |

Os orçamentos acima vêm da SPEC-002 e são hipóteses até a DEC-004 ser decidida.

## 5. User Stories

### US-001 — Abrir e pintar documentos grandes
**Como** ilustradora, **quero** abrir e pintar em documentos grandes, **para** não ser limitada pela memória do meu aparelho.
- **AC-001 [PERF]:** R-A (4096×4096, 30 camadas) preenchido a 100% abre e permite pintar com memória de trabalho ≤ 1,5 GB no desktop de referência.
- **AC-002 [BEH]:** Sob pressão de memória, tiles limpos são removidos e relidos do arquivo quando necessários, sem travar a edição.

### US-002 — Não perder trabalho
**Como** artista, **quero** que nada que pintei seja descartado da memória antes de estar salvo, **para** não perder trabalho.
- **AC-003 [BEH]:** Nenhum tile sujo é removido do cache antes de o commit correspondente ser confirmado.
- **AC-004 [BEH]:** Em um teste que remove tiles à força sob pressão, 0 tiles modificados são perdidos.

### US-003 — Desfazer sem custo extra
**Como** artista, **quero** desfazer traços sem que o histórico duplique todos os tiles, **para** que Undo seja rápido e leve.
- **AC-005 [BEH]:** O histórico guarda referências por hash, e o conteúdo idêntico é armazenado uma única vez.

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RNF-01.6
O SISTEMA DEVE dividir o raster de cada camada em tiles de 256×256 pixels, endereçados por coordenada (col, row). Um tile ausente DEVE ser interpretado como totalmente transparente e NÃO DEVE ocupar memória nem disco.

### FR-002 (Must) [BEH]
**Cobre:** RNF-01.6
O SISTEMA DEVE identificar o conteúdo de cada tile por hash BLAKE3 e DEVE armazenar uma única cópia de conteúdos idênticos, mesmo entre camadas e entre estados do histórico. O hash é calculado quando o tile é consolidado (fim do traço), e não a cada dab.

### FR-003 (Must) [PERF]
**Cobre:** RNF-01.6
O SISTEMA DEVE impor um orçamento de memória configurável por plataforma, contando tiles de CPU e a estimativa de memória de GPU em um único total, com limite rígido de 1,5 GB de trabalho em R-A no desktop de referência.

### FR-004 (Must) [BEH]
**Cobre:** RNF-01.6
QUANDO o total exceder o orçamento, O SISTEMA DEVE remover tiles limpos, do menos recentemente usado para o mais recente (LRU), e NÃO DEVE remover tiles sujos, em uso por um traço, visíveis na tela ou fixados por uma operação.

### FR-005 (Must) [BEH]
**Cobre:** RNF-01.6
QUANDO um tile removido for necessário, O SISTEMA DEVE relê-lo do arquivo por meio do `TileStore`, de forma assíncrona e sem bloquear o laço de quadros; enquanto isso, DEVE usar o nível de detalhe menor, se existir, ou deixar a região em branco por um quadro.

### FR-006 (Must) [BEH]
**Cobre:** RNF-01.6
O SISTEMA DEVE entregar os tiles modificados ao `document-engine` como parte de um `CommitBatch` (SPEC-002), e DEVE marcar cada tile como limpo somente depois da confirmação do commit (P-02).

### FR-007 (Must) [BEH]
**Cobre:** RNF-01.6
O SISTEMA DEVE compartilhar o conteúdo dos tiles entre o documento e o histórico (SPEC-003) por contagem de referências, de modo que um traço desfeito e refeito não copie os tiles inalterados.

### FR-008 (Should) [PERF]
**Cobre:** RNF-01.6
O SISTEMA DEVERIA pré-carregar tiles ao redor da área visível, na direção do movimento da visão, respeitando o orçamento.

### FR-009 (Should) [BEH]
**Cobre:** RNF-01.6
QUANDO o sistema operacional sinalizar baixa memória, O SISTEMA DEVERIA reduzir o orçamento e remover tiles limpos até o novo limite, sem perda de dados.

### FR-010 (Could) [PERF]
**Cobre:** RNF-01.6
O SISTEMA PODE manter tiles frios comprimidos em memória (zstd nível 3, DEC-007) em vez de descartá-los, quando isso reduzir a releitura do disco.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RNF-01.6
A memória de trabalho de R-A (4096×4096, 30 camadas) DEVE ficar ≤ 1,5 GB no desktop de referência, com remoção de tiles sob pressão.

### NFR-002 [PERF]
**Cobre:** RNF-01.6
Acerto no cache DEVE custar ≤ 50 µs por tile (hipótese). Leitura do viewport inicial (50 tiles, 12,5 MiB) do disco DEVE completar em ≤ 100 ms, coerente com a medição do spike (c) (45 a 65 ms).

### NFR-003 [BEH]
**Cobre:** RNF-01.6
Em 10.000 ciclos de pintura, remoção forçada e releitura, 0 tiles modificados DEVEM ser perdidos e 0 hashes divergentes DEVEM ser detectados.

## 8. Restrições

- `raster-engine` depende de `core-domain`, `scene-engine` e `color-engine` (docs/architecture/crates.toml); o cache lê o disco apenas pela interface `TileStore` implementada pelo `file-engine`, injetada pelo `document-engine`.
- O tile é a autoridade do pixel (P-04); o cache não guarda outra fonte da verdade.
- Entrada prevista (predição) NUNCA vai para tiles nem para o log (P-09).
- Tamanho 256×256, BLAKE3 e zstd nível 3 são hipóteses (DEC-007), que podem mudar antes da aprovação do formato `.rbsc` v1.0.0.

## 9. Decisões de Produto

- **D-001:** O orçamento conta bytes, e não tiles, porque o tile de 16 bits ocupa o dobro (512 KiB contra 256 KiB, segundo o spike (d)).
- **D-002:** A política de remoção é LRU com exclusão de tiles sujos, visíveis ou fixados.
- **D-003:** O render consome tiles por uma interface `TileSource` (SPEC-004), implementada pelo cache desta spec sobre o `TileStore` da SPEC-001.
- **D-004:** A remoção sob pressão do sistema operacional é "Should" no R1 porque os sinais variam entre plataformas; no desktop o limite fixo basta.
- **D-006:** Por decisão do PO (SPEC-015 D-003), os tiles são armazenados em 16 bits por canal em todas as plataformas (512 KiB por tile); os orçamentos desta spec contam bytes e passam a refletir esse tamanho.
- **D-007:** Condição para aprovar a CR-A (tiles de 16 bits em todas as plataformas): esta spec deve demonstrar que R-A cabe no orçamento por remoção de tiles. O spike (a) mediu que 30 camadas cheias em 16 bits (3.840 MiB) falham por falta de memória em Vulkan numa GPU integrada. Se não couber nos dispositivos do perfil mínimo (DEC-004), o plano alternativo é um modo de trabalho em 8 bits com aviso, que só vale com decisão do PO.
- **D-005:** O hash é calculado ao consolidar o tile, não por dab, para manter o custo da pintura (BLAKE3 cerca de 1 GB/s ou mais por núcleo, a medir).

## 10. Implementation FAQ

- **Q-001:** O tile maior em 16 bits muda o orçamento? **R:** Sim: o orçamento é em bytes (D-001); R-A em 16 bits tem o dobro do custo e depende da DEC-004 e do resultado do spike (d) para ser aceito em tablets.
- **Q-002:** O que acontece se a releitura de um tile falhar (arquivo corrompido)? **R:** O erro é entregue ao `document-engine`, que aciona a recuperação da SPEC-002 (FR de integridade); o cache não inventa conteúdo.
- **Q-003:** Tiles sujos podem estourar o orçamento? **R:** Sim, temporariamente; o `document-engine` força um commit antecipado quando a fração de tiles sujos passar de um limite (valor definido no design), para poder liberar memória.
- **Q-004:** Onde fica a memória de GPU? **R:** No `render-engine`, mas a estimativa entra no orçamento único (FR-003), para o total respeitar o limite.

## 11. Métricas de Sucesso

- R-A com 30 camadas preenchidas roda em ≤ 1,5 GB no desktop de referência.
- 0 tiles perdidos em 10.000 ciclos de remoção forçada.
- Taxa de acerto do cache ≥ 95% em pintura e navegação típicas (a medir).

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| 30 camadas visíveis em tablet excedem 256 MiB (360 MiB em 8 bits, 720 MiB em 16 bits, spike (d)) | Alta | Alto | Cache de composição por grupo (SPEC-004); decisão de profundidade para tablets (ADR-013); revisar no R4 |
| Pressão de memória em segundo plano no iPadOS e Android | Média | Alto | Reduzir o orçamento ao entrar em segundo plano; testes no R4 |
| Hash caro em documentos grandes | Baixa | Médio | Hash no fim do traço; em segundo plano |
| Tile sujo acumulado por commit lento | Média | Alto | Commit antecipado por limite de tiles sujos (Q-003) |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Tile totalmente transparente | Camada vazia | Nenhum tile armazenado |
| Duas camadas com o mesmo tile | Mesmo conteúdo | Um hash; uma cópia em memória |
| Memória acima do orçamento | 600 tiles limpos, limite de 512 MiB | Os menos recentes são removidos; sujos e visíveis ficam |
| Traço em andamento | 4 tiles sujos | Não removíveis até o commit confirmar |
| Tile removido e necessário | Rolagem para uma região descarregada | Releitura assíncrona; nível menor ou quadro em branco por um quadro |
