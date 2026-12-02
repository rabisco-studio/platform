# SPEC-020: Upload e download por URLs pré-assinadas

**Status:** requirements:draft
**Área:** backend
**Release:** R2
**Rigor:** anchored
**Tags:** security, contract
**ADRs:** ADR-011, ADR-008, ADR-007
**Depende de:** SPEC-019 (`QuotaService` e permissões de documento); SPEC-018 (autorização); SPEC-022 (TLS, criptografia, auditoria)
**Requisitos globais:** RNF-04.4, RNF-04.5, RNF-05.3, RNF-05.5

---

## 1. Overview

Esta spec define o upload e o download de blobs (tiles e assets) por URLs pré-assinadas do object storage: o cliente envia e baixa os bytes direto do armazenamento, sem passar pela aplicação. Os blobs são endereçados por hash, então conteúdo já existente não é reenviado. O servidor autoriza e assina; não lê nem interpreta o conteúdo (P-05).

## 2. Goals

- Mover os bytes sem sobrecarregar a aplicação.
- Evitar reenvio de conteúdo existente (deduplicação por hash).
- Suportar uploads grandes e retomáveis em redes instáveis.
- Manter autorização e integridade.

## 3. Non-Goals

- Sem o protocolo de operações: SPEC-021.
- Sem criptografia ponta a ponta (ADR-018).
- Sem processamento de imagem no servidor.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Backend (Java e Spring Boot, modular monolith) | Módulo do backend atrás de API HTTPS | Ambiente de desenvolvimento e de homologação (a definir; DEC-005) |

## 5. User Stories

### US-001 — Enviar sem reenviar o que já existe
**Como** ilustradora, **quero** que o app envie só o que mudou, **para** economizar tempo e dados.
- **AC-001 [BEH]:** Um blob com hash já existente não é reenviado.

### US-002 — Continuar um envio interrompido
**Como** usuária em rede instável, **quero** retomar o envio de onde parou, **para** não recomeçar.
- **AC-002 [BEH]:** Um upload de blob grande interrompido é retomado a partir da última parte confirmada.

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RNF-04.4, RNF-05.3
O SISTEMA DEVE emitir, mediante autorização e verificação de quota, URLs pré-assinadas de upload para blobs identificados por hash, com validade curta e escopo restrito à chave, ao tamanho e à soma de verificação.

### FR-002 (Must) [BEH]
**Cobre:** RNF-05.3
O SISTEMA DEVE informar, antes do upload, quais hashes já existem, para o cliente pular o envio.

### FR-003 (Must) [BEH]
**Cobre:** RNF-04.4
O SISTEMA DEVE emitir URLs pré-assinadas de download somente a quem tem permissão de leitura no documento que referencia o blob.

### FR-004 (Must) [BEH]
**Cobre:** RNF-05.3
O SISTEMA DEVE suportar upload em partes e retomável para blobs grandes, com confirmação por parte.

### FR-005 (Must) [BEH]
**Cobre:** RNF-04.5, RNF-04.4
O SISTEMA DEVE verificar a integridade do upload por soma de verificação aceita pelo object storage e rejeitar blobs divergentes; o cliente DEVE verificar o hash do conteúdo (BLAKE3) ao baixar.

### FR-006 (Should) [BEH]
**Cobre:** RNF-05.3
O SISTEMA DEVERIA remover blobs órfãos (não referenciados por nenhum documento ou versão) após um prazo de segurança, por tarefa assíncrona.

### FR-007 (Could) [BEH]
**Cobre:** RNF-05.5
O SISTEMA PODE servir downloads por CDN, mantendo a autorização por assinatura.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RNF-05.3
A emissão de uma URL pré-assinada DEVE responder em p95 ≤ 200 ms.

### NFR-002 [BEH]
**Cobre:** RNF-04.4
Uma URL expirada ou de outro blob NÃO DEVE permitir acesso (verificado por teste).

## 8. Restrições

- O servidor não lê o conteúdo dos blobs (P-05).
- O hash de conteúdo (BLAKE3, DEC-007) é verificado pelo cliente; o armazenamento verifica a soma de verificação de transporte.
- Interface S3-compatível; provedor decidido depois (DEC-005).
- Quota verificada antes de assinar (SPEC-019).

## 9. Decisões de Produto

- **D-001:** Blob endereçado por hash de conteúdo.
- **D-002:** URLs de vida curta e escopo mínimo.
- **D-003:** Coleta de órfãos só após prazo de segurança, para não apagar blobs de lotes em andamento.

## 10. Implementation FAQ

- **Q-001:** O servidor verifica o BLAKE3? **R:** Não lê o conteúdo; verifica a soma de verificação de transporte e o cliente verifica o BLAKE3 ao baixar.
- **Q-002:** E blobs enviados mas nunca referenciados? **R:** São coletados como órfãos após o prazo.

## 11. Métricas de Sucesso

- 0 blobs corrompidos entregues.
- 0 reenvios de hashes existentes.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| URL vazada | Baixa | Médio | Validade curta e escopo mínimo |
| Coleta apaga blob em uso | Baixa | Alto | Prazo de segurança e verificação de referências |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Hash existente | Consulta de 50 hashes | Cliente envia só os ausentes |
| URL expirada | Uso após 20 minutos | Recusada pelo armazenamento |
