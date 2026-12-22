# Mixer

Clique em **Mixer** na barra de ferramentas (ou pressione X) para abrir o mixer na parte de baixo
da janela. Ele tem um canal para cada faixa e o canal **Master** à direita.

![O mixer](../images/pt-BR/mixer.png)

## Um canal, de cima para baixo

- **Nome** da faixa. Os buses são marcados com **BUS**.
- **Efeitos** (inserts): a cadeia de efeitos da faixa, processada de cima para baixo. **+ Efeito**
  adiciona um. Veja [Efeitos](#efeitos).
- **Envios:** cópias do sinal da faixa indo para buses (veja abaixo). **+ Envio** adiciona um.
- **Saída:** para onde a faixa vai, **Master** ou um bus.
- Controle de **pan**: posição esquerda/direita. **C** é o centro; **50E** significa metade para a
  esquerda. Clique duas vezes para centralizar.
- **Fader** e medidor: o volume da faixa. Clique duas vezes no fader para voltá-lo a 0 dB. O medidor
  fica vermelho quando o sinal clipa.
- **M** mudo, **S** solo.

O canal **Master** tem seus próprios efeitos e fader, que afetam a mixagem inteira.

## Buses e envios

Um **bus** é uma faixa sem clipes que mixa os sinais enviados para ela. Use buses para compartilhar
um efeito entre várias faixas (um reverb comum, por exemplo) ou para controlar um grupo de faixas
com um só fader.

1. Clique em **+ Bus** no cabeçalho do mixer. Uma nova faixa de bus aparece.
2. Em uma faixa, escolha o bus em **+ Envio**. Aparece um controle de nível do envio.
3. Adicione um efeito ao bus, por exemplo um reverb com **Mix** em 100%.
4. Aumente o envio para colocar mais do efeito naquela faixa.

Os envios são **pós-fader** por padrão: abaixar o fader da faixa também abaixa o que ela envia.
Clique em **P** para tornar um envio **pré-fader**, independente do fader. ✕ remove o envio.

Para passar uma faixa inteira por um bus (por exemplo, para agrupar a bateria), escolha o bus como
**Saída** da faixa. Roteamentos que criariam um loop ficam acinzentados.

## Efeitos

- **Adicionar:** escolha em **+ Efeito** em um canal. O editor do efeito se abre.
- **Editar:** clique no nome do efeito no canal.
- **Desativar:** clique no ponto verde ao lado do nome para desligar o efeito sem removê-lo.
- **Reordenar ou remover:** use ◀ ▶ e **Remover** no editor do efeito.

![O editor do compressor](../images/pt-BR/compressor.png)

No editor de um efeito:

- Arraste um controle deslizante para mudar um ajuste. Clique duas vezes nele para voltar ao padrão.
- **Ativo / Desativado** liga e desliga o efeito.
- **A** cria uma trilha de [automação](automation.md) para aquele ajuste.
- Compressor, gate e limitador mostram **RG**: quanto estão reduzindo o sinal neste momento.

A [referência de efeitos](effects.md) descreve cada efeito e seus controles.
