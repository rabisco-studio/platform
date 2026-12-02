# SPEC-016: Interface desktop (Flutter): painéis, atalhos, temas, tutoriais, biblioteca local — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] ADR-003 aprovada com o resultado do spike (b).
- [ ] DEC-011 decidida (Linux).

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001, T-003 |
| FR-002 | T-002 |
| FR-003 | T-004 |
| FR-004 | T-005 |
| FR-005 | T-006 |
| FR-006 | T-007 |
| FR-007 | T-008 |
| FR-008 | T-009 |
| FR-009 | T-010 |
| NFR-001 | T-002 |
| NFR-002 | T-006 |

## 3. Tarefas

### T-001 — Casca do cliente e área de desenho
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** Spike (b) concluído, SPEC-004 T-001
**Checklist:**
- [ ] Projeto Flutter do cliente desktop
- [ ] Janela com painéis e área de desenho
- [ ] Canvas como textura do core
**AC:** O canvas do core aparece na janela.
**Arquivos:** `clients/desktop/lib/main.dart`
**Verificação:** `flutter test`

### T-002 — Ponte de eventos de ponteiro
**Requisito:** FR-002, NFR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-005 T-003
**Checklist:**
- [ ] Posição, pressão, inclinação e tempo
- [ ] Entrega em lote ao `input-engine`
- [ ] Benchmark de latência adicional
**AC:** A interface adiciona ≤ 8 ms (p95) ao pipeline de caneta.
**Arquivos:** `clients/desktop/lib/input/pointer_bridge.dart`
**Verificação:** `flutter test`

### T-003 — Painéis de camadas e propriedades
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-012 T-001
**Checklist:**
- [ ] Árvore de camadas com ocultar, bloquear, reordenar e agrupar
- [ ] Painel de propriedades básico
**AC:** As ações do painel chamam o core e refletem o estado.
**Arquivos:** `clients/desktop/lib/panels/`
**Verificação:** `flutter test`

### T-004 — Biblioteca local de documentos
**Requisito:** FR-003
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001, SPEC-002 T-002
**Checklist:**
- [ ] Criar, abrir, duplicar, renomear e excluir
- [ ] Miniaturas e recentes
- [ ] Oferta de recuperação
**AC:** As cinco ações funcionam; excluir pede confirmação.
**Arquivos:** `clients/desktop/lib/library/`
**Verificação:** `flutter test`

### T-005 — Atalhos de teclado
**Requisito:** FR-004
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Mapa padrão por plataforma
- [ ] Exibir atalhos na interface
**AC:** Os atalhos principais disparam as ações esperadas.
**Arquivos:** `clients/desktop/lib/shortcuts/`
**Verificação:** `flutter test`

### T-006 — Navegação por teclado
**Requisito:** FR-005, NFR-002
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-003, T-005
**Checklist:**
- [ ] Ordem de foco e foco visível
- [ ] Teste de interface que percorre todos os controles
**AC:** Todos os controles são alcançáveis por Tab.
**Arquivos:** `clients/desktop/test/focus_test.dart`
**Verificação:** `flutter test`

### T-007 — Temas claro e escuro
**Requisito:** FR-006
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Tokens de tema
- [ ] Seguir o tema do sistema; escolha persistida
**AC:** Os dois temas aparecem sem perda de contraste.
**Arquivos:** `clients/desktop/lib/theme/`
**Verificação:** `flutter test`

### T-008 — Layout responsivo da janela
**Requisito:** FR-007
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-003
**Checklist:**
- [ ] Faixas de largura e painéis recolhíveis
- [ ] Testes em tamanhos de janela diferentes
**AC:** Em janela estreita, nenhuma função fica inacessível.
**Arquivos:** `clients/desktop/lib/layout/`
**Verificação:** `flutter test`

### T-009 — Tutorial e dicas
**Requisito:** FR-008
**Prioridade:** Should | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Fluxo de primeira execução
- [ ] Dicas contextuais desativáveis
**AC:** O tutorial roda na primeira execução e pode ser desativado.
**Arquivos:** `clients/desktop/lib/onboarding/`
**Verificação:** `flutter test`

### T-010 — Empacotamento e CI por plataforma
**Requisito:** FR-009
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Build para Windows e macOS no CI
- [ ] Build de Linux, com o mesmo critério das demais plataformas Tier 1
**AC:** Builds verdes nas plataformas Tier 1.
**Arquivos:** `clients/desktop/README.md`
**Verificação:** `flutter build windows`

## 4. Ordem de execução

```
T-001
T-002  (após T-001)
T-003  (após T-001)
T-004  (após T-001)
T-005  (após T-001)
T-006  (após T-003, T-005)
T-007  (após T-001)
T-008  (após T-003)
T-009  (após T-001)
T-010  (após T-001)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| Latência da interface | T-002 | Resultado do spike (b) e plano B |
| Textura do canvas | T-001 | Medir no spike (b) |
| Diferenças entre plataformas | T-010 | CI por plataforma |
