# A interface

![A janela principal, com suas partes numeradas](../images/pt-BR/interface.png)

1. **Menu do projeto.** O nome do projeto atual. Clique nele para renomear o projeto, criar um novo,
   abrir um recente ou importar e exportar arquivos de projeto. Veja [Projetos](projects.md).
2. **Controles de transporte**, da esquerda para a direita:
   - ⏮ **Voltar ao início** (Home ou Enter)
   - ⏭ **Ir para o fim** do último clipe (End)
   - ▶ **Reproduzir / pausar** (Espaço)
   - ■ **Parar**
   - ● **Gravar** as faixas armadas (R) e, ao lado, ▾ **Opções de gravação**. Veja
     [Gravação](recording.md).
   - 🔁 **Loop** (L): repete a região de loop durante a reprodução.
3. **Visor de posição.** A posição do cursor de reprodução em compassos, tempos e ticks (em cima) e
   em minutos e segundos (embaixo).
4. **Andamento e metrônomo.** Digite um andamento em BPM (de 20 a 300) e pressione Enter, ou clique
   em **Tap** (ou pressione T) algumas vezes junto com a batida para defini-lo de ouvido. O
   andamento segue seus últimos toques; uma pausa de dois segundos encerra a sequência, e você pode
   desfazer a sequência inteira de uma vez. Ao lado ficam a fórmula de compasso e o botão
   **Metrônomo** (C), que toca um clique enquanto você reproduz ou grava.
5. **Ferramentas de edição**, da esquerda para a direita. Elas agem sobre a seleção; uma ferramenta
   fica acinzentada quando não há nada para ela fazer. Veja [Importar e editar áudio](editing.md).
   - ↶ **Desfazer** (⌘/Ctrl + Z) e ↷ **Refazer** (⇧ Shift + ⌘/Ctrl + Z)
   - ✂ **Dividir** (S): corta os clipes selecionados, ou todos os clipes da faixa selecionada, na
     posição do cursor de reprodução.
   - ⧉ **Duplicar** os clipes selecionados (⌘/Ctrl + D)
   - 🗑 **Excluir** os clipes selecionados, ou a faixa selecionada quando nenhum clipe está
     selecionado (Delete)
6. **Visualização e configurações**, da esquerda para a direita:
   - 🎚 **Mixer** (X): abre o mixer na parte de baixo. Veja [Mixer](mixer.md).
   - ⚙ **Configurações**: idioma e dispositivos de áudio. Veja [Configurações](settings.md).
   - ⓘ **Sobre o FreeDAW**: versão, atualizações e links.
   - 🧲 **Ajustar à grade** (N): edições e cliques que movem o cursor se alinham às linhas da grade
     visíveis.
   - 🔍 **Diminuir zoom** e **Aumentar zoom** (− e +).
7. **+ Faixa** adiciona uma faixa vazia abaixo da selecionada. **Importar…** adiciona arquivos de
   áudio.
8. **Régua.** Números dos compassos. Clique em qualquer ponto dela para levar o cursor de reprodução
   até lá (até a linha da grade mais próxima quando o ajuste à grade está ligado). A barra na borda
   de cima mostra a região de loop (azul quando o loop está ligado).
9. **Cabeçalho da faixa.** O nome e os controles da faixa: armar para gravação (●), mudo (**M**),
   solo (**S**), o menu ⋯, os controles de volume e pan e um medidor de nível. Veja
   [Importar e editar áudio](editing.md#faixas).
10. **Trilha.** Os clipes da faixa ao longo da linha do tempo. A linha vertical laranja é o cursor de
    reprodução.
11. **Barra de status.** Estado do salvamento, andamento de tarefas longas, erros (clique em um para
    dispensá-lo), falhas de áudio, o número de faixas, a taxa de amostragem, a edição (Web ou
    Desktop) e o medidor de nível do master.

## O painel inferior

A parte de baixo da janela mostra o **Mixer** ou o editor **Tune**. Abrir um fecha o outro. Arraste
a borda de cima do painel para deixá-lo mais alto ou mais baixo.

## Navegando

- **Rolar a linha do tempo:** Shift + roda do mouse, ou deslize para o lado no trackpad.
- **Zoom:** ⌘/Ctrl + roda do mouse, pinça no trackpad, ou as teclas + e −. O zoom pelas teclas
  mantém o cursor de reprodução no lugar.
- Durante a reprodução, a visualização acompanha o cursor de reprodução.
