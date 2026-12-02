# SPEC-019: Documentos, biblioteca, versões, quotas e backup na nuvem

**Status:** requirements:draft
**Área:** backend
**Release:** R2
**Rigor:** anchored
**Tags:** security, privacy, contract
**ADRs:** ADR-011, ADR-008, ADR-005
**Depende de:** SPEC-018 (identidade e autorização); SPEC-022 (privacidade, backup, auditoria)
**Requisitos globais:** RF-08.1, RF-08.3, RF-08.6, RF-08.7, RF-08.8, RNF-02.4, RNF-05.3

---

## 1. Overview

Esta spec define o módulo de documentos do backend: a biblioteca pessoal na nuvem (metadados), o histórico de versões com restauração, as quotas de armazenamento e o backup e a recuperação. Os blobs (tiles e assets) ficam em object storage, separados do banco relacional (RNF-05.3), identificados por hash. O servidor guarda metadados e blobs, mas não interpreta a cena (P-05).

## 2. Goals

- Listar e gerenciar documentos do usuário na nuvem.
- Manter versões e permitir restaurar sem perda.
- Controlar o armazenamento com quotas claras.
- Cumprir RPO de 5 minutos e RTO de 4 horas.

## 3. Non-Goals

- Sem upload e download de blobs em si: SPEC-020.
- Sem o protocolo de sincronização: SPEC-021.
- Sem compartilhamento: SPEC-023.
- Sem cobrança e planos: o modelo de negócio é decidido antes do R2; aqui apenas quotas.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Backend (Java e Spring Boot, modular monolith) | Módulo do backend atrás de API HTTPS | Ambiente de desenvolvimento e de homologação (a definir; DEC-005) |

## 5. User Stories

### US-001 — Ter minha biblioteca na nuvem
**Como** ilustradora, **quero** ver meus documentos em qualquer dispositivo, **para** continuar de onde parei.
- **AC-001 [BEH]:** A biblioteca lista os documentos do usuário com nome, miniatura e data da última alteração.

### US-002 — Voltar no tempo
**Como** artista, **quero** restaurar uma versão anterior, **para** desfazer um erro grande.
- **AC-002 [BEH]:** Restaurar cria uma nova versão com o conteúdo antigo e nunca apaga o histórico.

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RF-08.1
O SISTEMA DEVE manter a biblioteca de documentos do usuário na nuvem (identificador, nome, miniatura, datas e tamanho) com criar, renomear, listar e excluir.

### FR-002 (Must) [BEH]
**Cobre:** RF-08.3
O SISTEMA DEVE aceitar o salvamento automático dos clientes, atualizando a posição de cabeça (`head_seq`) do documento a cada lote de operações aceito pela sincronização (SPEC-021).

### FR-003 (Must) [BEH]
**Cobre:** RF-08.6
O SISTEMA DEVE manter um histórico de versões baseado em instantâneos periódicos mais o log de operações, cada versão com identificador, soma de verificação, referência ao documento e autor.

### FR-004 (Must) [BEH]
**Cobre:** RF-08.7
O SISTEMA DEVE restaurar uma versão anterior criando uma nova versão com o conteúdo antigo, sem apagar o histórico, e registrar a ação na auditoria.

### FR-005 (Must) [BEH]
**Cobre:** RF-08.8
O SISTEMA DEVE medir e limitar o armazenamento por usuário (quota), contando cada blob único uma vez, e, ao exceder a quota, rejeitar novas gravações com erro claro sem impedir a leitura nem a edição local.

### FR-006 (Should) [BEH]
**Cobre:** RF-08.6
O SISTEMA DEVERIA aplicar uma política de retenção de versões configurável por workspace, preservando as versões marcadas pelo usuário.

### FR-007 (Must) [BEH]
**Cobre:** RNF-02.4
O SISTEMA DEVE operar backup e recuperação com RPO ≤ 5 minutos e RTO ≤ 4 horas, validados por exercício de recuperação.

### FR-008 (Must) [BEH]
**Cobre:** RNF-05.3
O SISTEMA DEVE guardar blobs em object storage e metadados no banco relacional, separados, com blobs identificados por hash.

### FR-009 (Should) [BEH]
**Cobre:** RF-08.1
O SISTEMA DEVERIA excluir documentos por exclusão lógica seguida de remoção definitiva após um prazo documentado, em conformidade com a retenção (ADR-018).

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RNF-02.4
O exercício de recuperação DEVE comprovar RPO ≤ 5 min e RTO ≤ 4 h.

### NFR-002 [PERF]
**Cobre:** RF-08.1
A listagem da biblioteca DEVE responder em p95 ≤ 300 ms para até 1.000 documentos.

## 8. Restrições

- O servidor não interpreta a cena (P-05).
- Permissões verificadas no servidor (P-10).
- Blobs separados do banco relacional (RNF-05.3).
- Quota nunca bloqueia a edição local (P-02, ADR-008).

## 9. Decisões de Produto

- **D-001:** A restauração é sempre uma nova versão.
- **D-002:** Quotas contam blobs únicos por hash.
- **D-003:** A política de retenção é configurável por workspace, com padrão a definir pelo PO.

## 10. Implementation FAQ

- **Q-001 (aberta):** Quem gera os instantâneos da versão: o cliente ou um worker com o core Rust? Se o servidor os gera, ele precisa interpretar a cena, o que a P-05 proíbe. O padrão recomendado é o cliente gerar e enviar o instantâneo como blob, mantendo o servidor sem interpretar a cena; um worker Rust poderia ser introduzido depois, por decisão específica. **Impacto:** ADR-011, SPEC-021 e SPEC-022. **Quem responde:** arquiteto. Bloqueia `design:approved`.
- **Q-002:** O que ocorre ao exceder a quota? **R:** Novas gravações são rejeitadas com erro claro; leitura e edição local continuam (FR-005).

## 11. Métricas de Sucesso

- RPO e RTO comprovados no exercício de recuperação.
- 0 versões apagadas por restauração.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Custo de armazenamento antes do modelo de negócio | Alta | Médio | Quotas e retenção configurável |
| Instantâneos gerados pelo cliente inconsistentes | Média | Médio | Soma de verificação e validação na restauração |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Restaurar versão 3 | Versão atual 7 | Nova versão 8 com o conteúdo da 3 |
| Quota excedida | Gravar novo blob | Erro de quota; edição local segue |
