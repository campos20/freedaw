# Gravação

## Antes de começar

1. Conecte seu microfone ou interface de áudio.
2. Abra ⚙ **Configurações**, escolha seus dispositivos em **Dispositivos** e clique em **Aplicar**.
   Veja [Configurações](settings.md).
3. Calibre a latência uma vez para cada configuração (veja [abaixo](#calibração-de-latência)), para
   que as gravações fiquem alinhadas com o que você ouve.

> **Use fones de ouvido** ao gravar com o metrônomo ou outras faixas tocando, para que o microfone
> não os capte.

Na edição web, o navegador pede permissão para usar o microfone na primeira vez que você arma uma
faixa. Permita, ou a gravação não vai funcionar.

## Escolhendo a entrada

Cada faixa grava de um canal de entrada (mono) ou de um par (estéreo). Abra o menu ⋯ da faixa e
escolha em **Entrada**: **Ent. 1**, **Ent. 2**… para mono, **Ent. 1+2** para estéreo.

![O menu da faixa](../images/pt-BR/track-menu.png)

**Monitorar entrada** envia o que a entrada capta para seus alto-falantes ou fones, mesmo com a
reprodução parada, para você se ouvir através dos efeitos do FreeDAW. Se a sua interface tem
monitoramento direto próprio, deixe esta opção desligada para não se ouvir duas vezes.

## Gravando um take

1. **Arme** a faixa: clique no botão ● dela. Ele fica vermelho e o medidor mostra o nível da
   entrada. Cante ou toque e confira se o medidor não chega ao vermelho.

   ![Uma faixa armada mostrando o nível da entrada](../images/pt-BR/armed-track.png)

2. Leve o cursor de reprodução até onde quer começar.
3. Pressione **R** ou clique em ● **Gravar** no transporte. Depois da contagem, a gravação começa.
4. Pressione **Espaço**, **R** ou ■ **Parar** para terminar.

A gravação vira um clipe novo na faixa armada, com o nome da faixa (por exemplo, "Voz take 1").
Você pode armar várias faixas para gravá-las ao mesmo tempo, cada uma da sua entrada. Armar e
monitorar não são salvos com o projeto; arme as faixas de novo depois de reabri-lo.

## Contagem e punch

Clique em ▾ ao lado do botão Gravar.

![Opções de gravação](../images/pt-BR/record-options.png)

- **Contagem:** toca o metrônomo por **1 compasso** ou **2 compassos** antes de a gravação começar,
  ou **Desligado**.
- **Punch in/out na região de loop:** grava só dentro da região de loop, para você refazer um
  trecho sem mexer no resto. Comece a reprodução antes da região; a gravação começa e para sozinha.

> A região de loop ainda não pode ser alterada pela interface: projetos novos fazem loop nos
> primeiros 8 segundos (compassos 1 a 5 a 120 BPM).

Com o **Loop** ligado, cada passagem pelo loop vira um take separado.

## Calibração de latência

O som leva um pouco de tempo para passar pelo computador e pela interface. O FreeDAW desloca as
gravações para trás por esse atraso de ida e volta, para que fiquem alinhadas com as outras faixas
e com o clique. Até você calibrar, ele usa uma estimativa. A calibração mede o atraso real:

1. Conecte um cabo de uma **saída** da sua interface a uma **entrada**.
2. Abaixe o volume dos alto-falantes (o teste toca cliques altos).
3. Abra ⚙ **Configurações**. Em **Compensação de latência**, escolha a entrada onde o cabo está
   ligado (**Entrada de loopback**) e clique em **Calibrar**.
4. O FreeDAW toca o metrônomo por alguns segundos, grava de volta e mostra o atraso medido.

O valor fica guardado para essa combinação de dispositivos, taxa de amostragem e tamanho do buffer.
Calibre de novo quando mudar qualquer um deles. Se nenhum clique for detectado, confira o cabo e o
canal de entrada e aumente um pouco o volume da saída.

## Problemas durante a gravação

- **"A gravação atrasou e houve perda de áudio"**: o computador não deu conta. O take tem uma lacuna
  e o nome dele inclui "(áudio perdido)". Experimente um buffer maior em
  [Configurações](settings.md) ou grave menos faixas ao mesmo tempo.
- Veja [Solução de problemas](troubleshooting.md) para mais.
