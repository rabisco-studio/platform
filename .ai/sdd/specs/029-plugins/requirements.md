# SPEC-029: Plugins WASM (ADR-012)

**Status:** requirements:draft
**Área:** core
**Release:** R5
**Rigor:** anchored
**Tags:** security, contract
**ADRs:** ADR-012, ADR-014, ADR-018
**Depende de:** SPEC-003 (operações); SPEC-005 (ferramentas internas que já usam a interface `Tool`); SPEC-016 (interface de gestão)
**Requisitos globais:** RNF-07.5

---

## 1. Overview

Esta spec define o sistema de plugins: extensões em WebAssembly executadas em sandbox, com permissões por capacidade concedidas pelo usuário e uma API estável e versionada em `contracts/plugin-api/`. As ferramentas internas já usam a mesma interface `Tool` desde a Fase 2, então plugins adicionam ferramentas e ações sem reescrever o núcleo. O crate `plugin-engine` é só um esqueleto até esta fase (ADR-012).

## 2. Goals

- Permitir estender o editor sem alterar o núcleo.
- Isolar plugins por sandbox e por capacidades.
- Manter uma API estável e versionada.
- Dar ao usuário controle e visibilidade sobre o que cada plugin pode fazer.

## 3. Non-Goals

- Sem bibliotecas nativas carregadas dinamicamente (ADR-012).
- Sem loja ou distribuição pública de plugins: política de distribuição é decidida à parte.
- Sem plugins que alterem o formato `.rbsc`.
- Sem acesso a arquivos arbitrários do sistema.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop (Windows, macOS; Linux melhor esforço) | Recurso do editor desktop | Desktop e notebook de referência (DEC-004, aberta) |
| iPadOS | WASM interpretado (sem JIT); desempenho reduzido | Tablet de referência (R4 em diante) |

## 5. User Stories

### US-001 — Instalar uma extensão
**Como** ilustradora, **quero** instalar um plugin que adiciona uma ferramenta, **para** estender o editor.
- **AC-001 [BEH]:** Antes de ativar, o plugin lista as permissões pedidas e o usuário concede ou nega cada uma.

### US-002 — Confiar no que roda
**Como** usuária, **quero** que um plugin nunca leia meus documentos sem permissão, **para** proteger meu trabalho.
- **AC-002 [BEH]:** Um plugin sem a capacidade de leitura não consegue ler o documento nem a rede.

## 6. Requisitos Funcionais

### FR-001 (Should) [BEH]
**Cobre:** RNF-07.5
O SISTEMA DEVERIA executar plugins em WebAssembly dentro de um sandbox, com limites de memória e de tempo de execução, sem acesso direto ao sistema.

### FR-002 (Should) [BEH]
**Cobre:** RNF-07.5
O SISTEMA DEVERIA exigir permissões por capacidade (ler o documento, criar camadas, acessar a rede, entre outras) concedidas pelo usuário, revogáveis e registradas.

### FR-003 (Should) [CONF]
**Cobre:** RNF-07.5
O SISTEMA DEVERIA expor aos plugins uma API estável e versionada, definida em `contracts/plugin-api/`, com teste de conformidade e política de compatibilidade entre versões.

### FR-004 (Should) [BEH]
**Cobre:** RNF-07.5
O SISTEMA DEVERIA permitir que plugins registrem ferramentas pela interface `Tool` do `core-domain`, a mesma das ferramentas internas.

### FR-005 (Should) [BEH]
**Cobre:** RNF-07.5
O SISTEMA DEVERIA fazer toda alteração do documento por um plugin passar pelo modelo de operações (desfazível e auditável), e NÃO DEVE permitir escrita direta na árvore ou nos tiles.

### FR-006 (Should) [BEH]
**Cobre:** RNF-07.5
O SISTEMA DEVERIA empacotar plugins com manifesto (nome, versão, versão da API, capacidades) e hash de integridade, e verificar a integridade antes de carregar.

### FR-007 (Should) [BEH]
**Cobre:** RNF-07.5
O SISTEMA DEVERIA permitir instalar, ativar, desativar e remover plugins, e isolar falhas: um plugin que falha ou excede limites é interrompido sem afetar o editor.

### FR-008 (Should) [BEH]
**Cobre:** RNF-07.5
O SISTEMA DEVERIA registrar na auditoria local o uso de capacidades sensíveis (rede, leitura do documento) e exigir confirmação explícita ao conceder acesso à rede.

## 7. Requisitos Não Funcionais

### NFR-001 [SEC]
**Cobre:** RNF-07.5
Um plugin NÃO DEVE conseguir acessar recursos fora das capacidades concedidas (verificado por suíte de testes adversariais).

### NFR-002 [PERF]
**Cobre:** RNF-07.5
A sobrecarga de uma chamada do plugin ao host DEVE ser ≤ 50 µs (hipótese) e a ativação de um plugin ≤ 200 ms.

## 8. Restrições

- `plugin-engine` depende apenas de `core-domain` (docs/architecture/crates.toml; P-01); o `document-engine` fornece o host.
- Sem bibliotecas nativas carregadas dinamicamente (ADR-012).
- Todo efeito sobre o documento é uma operação (P-03).
- A API só muda em `contracts/plugin-api/`, com versão e teste de conformidade (P-06).
- Em iOS o WASM é interpretado, com desempenho menor (ADR-012).

## 9. Decisões de Produto

- **D-001:** Capacidades concedidas pelo usuário, nunca implícitas.
- **D-002:** Plugins não escrevem na árvore: pedem operações.
- **D-003:** A distribuição de plugins (loja, assinatura) é decidida em spec ou ADR própria.

## 10. Implementation FAQ

- **Q-001:** Qual runtime WASM usar? **R:** A avaliação (licença, tamanho, suporte a iOS sem JIT, WASM no navegador) é a primeira tarefa; o runtime fica atrás de uma interface do `plugin-engine`.
- **Q-002:** Plugins funcionam na web? **R:** Em tese sim (o navegador executa WASM), mas a política para a web é definida na etapa de design.

## 11. Métricas de Sucesso

- 0 escapes de sandbox na suíte adversarial.
- API com teste de conformidade em todas as versões suportadas.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Escape do sandbox | Baixa | Alto | Runtime auditado, limites e suíte adversarial |
| WASM interpretado em iOS é lento | Alta | Médio | Documentar o limite; recursos pesados fora de plugins |
| Plugin malicioso com acesso à rede | Média | Alto | Consentimento explícito e auditoria local |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Plugin sem capacidade de rede | Tenta abrir conexão | Chamada negada e registrada |
| Plugin que trava | Excede o limite de tempo | Interrompido; editor continua |
