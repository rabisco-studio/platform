# Resumo das specs (spec-summary)

Roteador das 37 specs do plano: **uma linha por spec** e os links para os documentos. Aqui não há status, fase nem rigor: isso é fato de outro arquivo (fonte única). Para o estágio de cada spec veja o [INDEX.md](../INDEX.md) (gerado), para o catálogo o [spec-catalog.csv](../../../docs/requirements/spec-catalog.csv) e para a cobertura o [coverage.md](../../../docs/requirements/coverage.md).

**Como manter:** o `sdd-check` exige uma linha para cada spec do catálogo e o link da pasta de cada spec escrita. `make new-spec N=018` preenche a coluna "Documentos" sozinho; a linha de resumo já existe e é ajustada à mão quando a spec for escrita.

| Spec | O que é | Documentos |
|---|---|---|
| SPEC-001 | Estrutura em memória que representa o documento: pranchetas, grupos, camadas raster, vetor e máscaras; base do formato `.rbsc` | [requirements](001-scene-graph/requirements.md) · [design](001-scene-graph/design.md) · [tasks](001-scene-graph/tasks.md) |
| SPEC-002 | Como o usuário cria, abre, salva e recupera documentos `.rbsc`: autosave, proteção contra queda, migração e dono único do DDL | [requirements](002-rbsc-format/requirements.md) · [design](002-rbsc-format/design.md) · [tasks](002-rbsc-format/tasks.md) |
| SPEC-003 | Envelope de operação, Undo/Redo e regras de persistência; preparado para sincronização, mas local nesta fase | [requirements](003-operations-undo/requirements.md) · [design](003-operations-undo/design.md) · [tasks](003-operations-undo/tasks.md) |
| SPEC-004 | Render de camadas raster e vetor no mesmo canvas: contexto de GPU, composição e modos de mesclagem | [requirements](004-rabisco-render/requirements.md) · [design](004-rabisco-render/design.md) · [tasks](004-rabisco-render/tasks.md) |
| SPEC-005 | Pipeline de pintura raster: da entrada de caneta ou mouse ao commit dos tiles no log de operações (pincel, stamping na GPU, predição de traço) | [requirements](005-brush-painting/requirements.md) · [design](005-brush-painting/design.md) · [tasks](005-brush-painting/tasks.md) |
| SPEC-006 | Tiles e orçamento de memória das camadas raster | [requirements](006-raster-tiles-memory/requirements.md) · [design](006-raster-tiles-memory/design.md) · [tasks](006-raster-tiles-memory/tasks.md) |
| SPEC-007 | Seleção e transformação de regiões | [requirements](007-raster-selection/requirements.md) · [design](007-raster-selection/design.md) · [tasks](007-raster-selection/tasks.md) |
| SPEC-008 | Máscaras raster, transparência e máscaras de grupo | [requirements](008-raster-masks-alpha/requirements.md) · [design](008-raster-masks-alpha/design.md) · [tasks](008-raster-masks-alpha/tasks.md) |
| SPEC-009 | Paths vetoriais: Bézier, preenchimentos e transformação | [requirements](009-vector-paths/requirements.md) · [design](009-vector-paths/design.md) · [tasks](009-vector-paths/tasks.md) |
| SPEC-010 | Formas geométricas, contornos e operações booleanas | [requirements](010-vector-shapes/requirements.md) · [design](010-vector-shapes/design.md) · [tasks](010-vector-shapes/tasks.md) |
| SPEC-011 | Texto vetorial editável | [requirements](011-vector-text/requirements.md) · [design](011-vector-text/design.md) · [tasks](011-vector-text/tasks.md) |
| SPEC-012 | Composição híbrida: grupos, ordem, pranchetas, edição não destrutiva e conversão de vetor para raster | [requirements](012-rabisco-composition/requirements.md) · [design](012-rabisco-composition/design.md) · [tasks](012-rabisco-composition/tasks.md) |
| SPEC-013 | Importação e exportação de PNG, JPEG, WebP, ORA, SVG e PDF | [requirements](013-import-export/requirements.md) · [design](013-import-export/design.md) · [tasks](013-import-export/tasks.md) |
| SPEC-014 | Filtros e ajustes básicos | [requirements](014-basic-filters/requirements.md) · [design](014-basic-filters/design.md) · [tasks](014-basic-filters/tasks.md) |
| SPEC-015 | Pipeline de cor e perfis (ADR-013) | [requirements](015-color-pipeline/requirements.md) · [design](015-color-pipeline/design.md) · [tasks](015-color-pipeline/tasks.md) |
| SPEC-016 | Interface desktop em Flutter: painéis, atalhos, temas, tutoriais e biblioteca local | [requirements](016-desktop-ui/requirements.md) · [design](016-desktop-ui/design.md) · [tasks](016-desktop-ui/tasks.md) |
| SPEC-017 | Mistura de cores básica (smudge) | [requirements](017-color-mixing/requirements.md) · [design](017-color-mixing/design.md) · [tasks](017-color-mixing/tasks.md) |
| SPEC-018 | Identidade e autenticação de usuários | [requirements](018-identity/requirements.md) · [design](018-identity/design.md) · [tasks](018-identity/tasks.md) |
| SPEC-019 | Documentos, biblioteca, versões, quotas e backup na nuvem | [requirements](019-documents-versions/requirements.md) · [design](019-documents-versions/design.md) · [tasks](019-documents-versions/tasks.md) |
| SPEC-020 | Upload e download de arquivos por URLs pré-assinadas | [requirements](020-presigned-upload/requirements.md) · [design](020-presigned-upload/design.md) · [tasks](020-presigned-upload/tasks.md) |
| SPEC-021 | Protocolo de sincronização, como contrato (ADR-008 e ADR-009) | [requirements](021-sync-protocol/requirements.md) · [design](021-sync-protocol/design.md) · [tasks](021-sync-protocol/tasks.md) |
| SPEC-022 | Fundação do backend: segurança, observabilidade, privacidade e escalabilidade | [requirements](022-backend-foundation/requirements.md) · [design](022-backend-foundation/design.md) · [tasks](022-backend-foundation/tasks.md) |
| SPEC-023 | Compartilhamento de documentos e permissões | [requirements](023-sharing-permissions/requirements.md) · [design](023-sharing-permissions/design.md) · [tasks](023-sharing-permissions/tasks.md) |
| SPEC-024 | Colaboração em tempo real (ADR-010) | [requirements](024-realtime-collab/requirements.md) · [design](024-realtime-collab/design.md) · [tasks](024-realtime-collab/tasks.md) |
| SPEC-025 | Comentários e revisão | [requirements](025-comments/requirements.md) · [design](025-comments/design.md) · [tasks](025-comments/tasks.md) |
| SPEC-026 | Clientes iPadOS e Android, com gestos multitouch | [requirements](026-mobile-clients/requirements.md) · [design](026-mobile-clients/design.md) · [tasks](026-mobile-clients/tasks.md) |
| SPEC-027 | Cliente web (ADR-004) | [requirements](027-web-client/requirements.md) · [design](027-web-client/design.md) · [tasks](027-web-client/tasks.md) |
| SPEC-028 | Interface responsiva entre dispositivos | [requirements](028-responsive-ui/requirements.md) · [design](028-responsive-ui/design.md) · [tasks](028-responsive-ui/tasks.md) |
| SPEC-029 | Plugins em WebAssembly com sandbox (ADR-012) | [requirements](029-plugins/requirements.md) · [design](029-plugins/design.md) · [tasks](029-plugins/tasks.md) |
| SPEC-030 | Importação de PSD (ADR-016) | [requirements](030-psd-import/requirements.md) · [design](030-psd-import/design.md) · [tasks](030-psd-import/tasks.md) |
| SPEC-031 | Suporte a CMYK | [requirements](031-cmyk/requirements.md) · [design](031-cmyk/design.md) · [tasks](031-cmyk/tasks.md) |
| SPEC-032 | Editor de pincéis e mistura úmida | [requirements](032-brush-editor/requirements.md) · [design](032-brush-editor/design.md) · [tasks](032-brush-editor/tasks.md) |
| SPEC-033 | Filtros avançados | [requirements](033-advanced-filters/requirements.md) · [design](033-advanced-filters/design.md) · [tasks](033-advanced-filters/tasks.md) |
| SPEC-034 | Vetorização de imagens raster | [requirements](034-vectorization/requirements.md) · [design](034-vectorization/design.md) · [tasks](034-vectorization/tasks.md) |
| SPEC-035 | Tipografia avançada | [requirements](035-advanced-typography/requirements.md) · [design](035-advanced-typography/design.md) · [tasks](035-advanced-typography/tasks.md) |
| SPEC-036 | Painéis personalizáveis | [requirements](036-custom-panels/requirements.md) · [design](036-custom-panels/design.md) · [tasks](036-custom-panels/tasks.md) |
| SPEC-037 | Acessibilidade e internacionalização | [requirements](037-a11y-i18n/requirements.md) · [design](037-a11y-i18n/design.md) · [tasks](037-a11y-i18n/tasks.md) |

"—" na coluna Documentos significa que a spec ainda é **planejada**: não existe pasta. As linhas das specs planejadas descrevem só o que o título do catálogo diz; o escopo real nasce em cada `requirements.md`.
