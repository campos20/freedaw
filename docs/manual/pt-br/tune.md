# Tune

O Tune permite corrigir afinação e tempo **nota por nota**. Ele funciona em gravações de uma única
voz ou instrumento tocando uma nota por vez: vozes, baixo, instrumentos solo. Não foi feito para
acordes nem para mixagens completas.

Suas edições são salvas com o projeto, e a gravação original nunca é alterada: você pode redefinir
qualquer nota a qualquer momento.

## Abrindo um clipe

Clique duas vezes em um clipe. O FreeDAW o analisa (a barra de status mostra **Analisando
afinação…**) e o abre no editor Tune, na parte de baixo da janela, com as notas encontradas, a
tonalidade detectada e o andamento da música.

![O editor Tune](../images/pt-BR/tune.png)

- Cada **nota** é um bloco posicionado na sua altura (o teclado à esquerda mostra qual nota) e no
  seu tempo. A linha dentro dele é a afinação que você realmente cantou, incluindo deslizes e
  vibrato.
- O rótulo acima de uma nota mostra o nome da nota mais próxima e quanto ela está desviada em
  **cents** (centésimos de semitom): **G4 −21¢** está 21 cents abaixo de G4.
- A régua no alto mostra os segundos desde o início do clipe. Linhas verticais suaves marcam os
  tempos.
- O selo no canto superior esquerdo mostra **TUNE** quando você ouve o resultado afinado e **ORIG**
  quando ouve o original.

## Editando notas

| Para                       | Faça                                                                                                |
| -------------------------- | --------------------------------------------------------------------------------------------------- |
| Selecionar uma nota        | Clique nela. Shift + clique adiciona à seleção; arraste numa área vazia para selecionar várias.     |
| Selecionar todas / nenhuma | ⌘/Ctrl + A / Escape (com o ponteiro sobre o editor)                                                 |
| Mudar a afinação           | Arraste a nota para cima ou para baixo. Ela se alinha aos semitons; segure Alt para afinação livre. |
| Mover um semitom           | ↑ / ↓. Com Shift: uma oitava.                                                                       |
| Mover no tempo             | Arraste a nota para o lado.                                                                         |
| Alongar ou encurtar        | Arraste a borda esquerda ou direita da nota.                                                        |
| Corrigir uma nota          | Clique duas vezes nela. Com uma seleção, clicar duas vezes em uma das notas corrige todas.          |
| Corrigir a seleção         | C. Sem nada selecionado, todas as notas são corrigidas.                                             |
| Dividir uma nota em duas   | Alt + clique duplo onde quer cortar.                                                                |

**Navegação:** a roda do mouse rola, ⌘/Ctrl + roda dá zoom no tempo, Alt + roda dá zoom na
afinação. Clique na régua para mover o cursor de reprodução. **Zoom** enquadra a seleção (ou todas
as notas), e **Seguir** mantém o cursor de reprodução visível durante a reprodução.

## O painel lateral

![O painel lateral do Tune](../images/pt-BR/tune-panel.png)

- **A/B afinado / A/B original:** alterna entre ouvir suas edições e a gravação original.
- **Escala:** a tonalidade usada pela correção automática. A tonalidade detectada aparece marcada
  como **(detectada)**. Escolha **Cromática** para permitir todos os semitons.

### Correção automática

Corrige as notas selecionadas, ou todas as notas quando nenhuma está selecionada, quando você
clica em **Corrigir afinação** ou pressiona C. Clicar duas vezes em uma nota corrige só essa nota,
com os mesmos ajustes:

- **Centro da afinação:** o quanto cada nota se move em direção à nota mais próxima da escala.
  100% chega exatamente nela; 50% vai até a metade, para um resultado mais natural.
- **Desvio da afinação:** o quanto da oscilação lenta dentro de cada nota é achatado.
- **Vibrato:** o quanto do vibrato é removido. Mantenha baixo para preservar a expressão.

![Depois da correção automática: cada nota na sua nota da escala](../images/pt-BR/tune-corrected.png)

### Quantizar tempo

Aproxima o início das notas de uma grade rítmica no andamento do projeto; depois clique em
**Quantizar**:

- **Grade:** notas de 1/4, 1/8, 1/16 ou 1/32.
- **± ms (tolerância):** só se movem as notas que estão até essa distância de uma linha da grade,
  então notas tocadas fora da grade de propósito ficam onde estão.
- **Intensidade:** o quanto as notas se aproximam da grade. 100% chega exatamente nela.

### Seleção

Ajusta diretamente as notas selecionadas:

- **Desvio** e **Vibrato:** os mesmos da correção automática, só para as notas selecionadas.
- **Ajustar:** move as notas selecionadas para o semitom mais próximo.
- **Redefinir:** devolve as notas selecionadas a como foram cantadas.
- **Redefinir tudo:** devolve todas as notas do clipe.

## Dicas

- Comece com a correção automática em ajustes moderados e depois corrija notas individuais à mão.
- Use o A/B com frequência: correções pequenas costumam soar melhor.
- Se uma nota for detectada errada (por exemplo, duas notas como uma só), divida-a primeiro.
- Todas as edições do Tune fazem parte do histórico normal de desfazer (⌘/Ctrl + Z).
- Clique em ✕ no painel para fechar o editor. Os clipes editados continuam tocando afinados.
