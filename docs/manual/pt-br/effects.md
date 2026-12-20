# Referência de efeitos

Os efeitos embutidos do FreeDAW. Adicione-os por **+ Efeito** em qualquer canal do
[mixer](mixer.md), incluindo buses e o master. Clique duas vezes em qualquer controle deslizante
para voltá-lo ao padrão.

## EQ

Molda o timbre com oito bandas. Cada banda reforça ou atenua em torno da sua frequência.

![O editor do EQ](../images/pt-BR/eq.png)

- **Arraste um ponto numerado** na curva para mudar a frequência (para os lados) e o ganho (para
  cima e para baixo) daquela banda. Arrastar uma banda a liga.
- A tabela abaixo da curva tem uma linha por banda:

| Controle       | Faixa de valores   | O que faz                                                                                                   |
| -------------- | ------------------ | ----------------------------------------------------------------------------------------------------------- |
| (caixa)        | ligada / desligada | Liga a banda (**ligada**).                                                                                  |
| **Tipo**       | veja abaixo        | O formato da banda (**tipo**).                                                                              |
| **Frequência** | 20 Hz – 20 kHz     | Onde a banda atua (**frequência**).                                                                         |
| **Ganho**      | −24 a +24 dB       | Quanto ela reforça ou atenua (**ganho**). Bandas de corte de graves, corte de agudos e notch não têm ganho. |
| **Q**          | 0,1 – 18           | Largura: valores baixos afetam uma região larga; valores altos, uma região estreita.                        |

Tipos de banda:

- **Corte de graves** remove tudo abaixo da frequência (ronco, ruído de manuseio).
- **Shelf de graves** reforça ou atenua tudo abaixo da frequência.
- **Sino** reforça ou atenua em torno da frequência.
- **Shelf de agudos** reforça ou atenua tudo acima da frequência.
- **Corte de agudos** remove tudo acima da frequência.
- **Notch** remove uma faixa estreita (um zumbido ou uma ressonância).

**Saída** (−24 a +24 dB) define o nível depois do EQ.

## Compressor

Equilibra o nível: quando o sinal fica mais alto que o limiar, ele é abaixado.

| Controle        | Faixa de valores | Padrão | O que faz                                                                  |
| --------------- | ---------------- | ------ | -------------------------------------------------------------------------- |
| **Limiar**      | −60 – 0 dB       | −18 dB | Nível a partir do qual a compressão começa.                                |
| **Razão**       | 1:1 – 20:1       | 4:1    | A força: em 4:1, 4 dB acima do limiar saem como 1 dB acima.                |
| **Ataque**      | 0,1 – 100 ms     | 10 ms  | A rapidez da reação. Ataques mais lentos deixam passar o início das notas. |
| **Liberação**   | 10 – 1000 ms     | 100 ms | A rapidez com que solta depois que o sinal cai.                            |
| **Joelho**      | 0 – 24 dB        | 6 dB   | Suaviza a transição em torno do limiar.                                    |
| **Compensação** | 0 – 24 dB        | 0 dB   | Aumenta o nível depois da compressão.                                      |
| **Mix**         | 0 – 100%         | 100%   | Mistura com o sinal sem compressão ("compressão paralela").                |

## Gate

Silencia o sinal quando ele cai abaixo de um limiar, para cortar ruído e vazamento entre as notas.

| Controle      | Faixa de valores | Padrão | O que faz                                                  |
| ------------- | ---------------- | ------ | ---------------------------------------------------------- |
| **Limiar**    | −80 – 0 dB       | −50 dB | Abaixo deste nível, o gate fecha.                          |
| **Faixa**     | 0 – 80 dB        | 80 dB  | Quanto ele abaixa quando fechado (80 dB é quase silêncio). |
| **Ataque**    | 0,1 – 50 ms      | 1 ms   | A rapidez com que abre.                                    |
| **Retenção**  | 0 – 500 ms       | 20 ms  | Quanto tempo fica aberto depois que o sinal cai.           |
| **Liberação** | 5 – 1000 ms      | 100 ms | A rapidez com que fecha.                                   |

## Limitador

Impede que o sinal passe de um teto, normalmente como último efeito no master.

| Controle             | Faixa de valores | Padrão | O que faz                                             |
| -------------------- | ---------------- | ------ | ----------------------------------------------------- |
| **Ganho de entrada** | 0 – 24 dB        | 0 dB   | Empurra o sinal para dentro do limitador (mais alto). |
| **Teto**             | −24 – 0 dB       | −1 dB  | O nível máximo de saída.                              |
| **Liberação**        | 1 – 1000 ms      | 50 ms  | A rapidez com que se recupera.                        |

## Delay

Ecos.

| Controle            | Faixa de valores   | Padrão    | O que faz                                                    |
| ------------------- | ------------------ | --------- | ------------------------------------------------------------ |
| **Tempo**           | 1 – 2000 ms        | 375 ms    | Tempo entre os ecos (quando **Sincronia** está desligada).   |
| **Sincronia**       | veja abaixo        | Desligado | Prende o tempo ao andamento.                                 |
| **Realimentação**   | 0 – 95%            | 35%       | Quantos ecos: valores maiores repetem por mais tempo.        |
| **Mix**             | 0 – 100%           | 25%       | Nível do eco. Use 100% em um bus alimentado por envios.      |
| **Pingue-pongue**   | ligado / desligado | desligado | Os ecos alternam entre esquerda e direita.                   |
| **Corte de graves** | 20 – 2000 Hz       | 80 Hz     | Remove os graves dos ecos.                                   |
| **Corte de agudos** | 500 Hz – 20 kHz    | 8 kHz     | Remove os agudos dos ecos, para um som mais escuro, vintage. |

Valores de sincronia: **Desligado**, **1/4**, **1/8**, **1/8 pontuada**, **1/8 tercina**, **1/16**,
**1/2**.

## Reverb

Simula uma sala ou um salão.

| Controle          | Faixa de valores | Padrão | O que faz                                                         |
| ----------------- | ---------------- | ------ | ----------------------------------------------------------------- |
| **Pré-delay**     | 0 – 200 ms       | 10 ms  | Intervalo antes de o reverb começar; mantém o som seco nítido.    |
| **Tamanho**       | 0 – 100%         | 50%    | Tamanho do espaço simulado.                                       |
| **Decaimento**    | 0,2 – 20 s       | 2 s    | Quanto tempo o reverb dura.                                       |
| **Amortecimento** | 1 kHz – 20 kHz   | 6 kHz  | Os agudos acima disso somem mais rápido, para um som mais quente. |
| **Largura**       | 0 – 100%         | 100%   | Largura estéreo: 0% é mono.                                       |
| **Mix**           | 0 – 100%         | 25%    | Nível do reverb. Use 100% em um bus alimentado por envios.        |

## Chorus

Encorpa um som com cópias levemente desafinadas.

| Controle          | Faixa de valores | Padrão | O que faz                                                        |
| ----------------- | ---------------- | ------ | ---------------------------------------------------------------- |
| **Velocidade**    | 0,05 – 5 Hz      | 0,8 Hz | Velocidade do movimento.                                         |
| **Profundidade**  | 0 – 10 ms        | 3 ms   | Quantidade de movimento.                                         |
| **Delay**         | 1 – 30 ms        | 7 ms   | Atraso base das cópias.                                          |
| **Realimentação** | 0 – 90%          | 0%     | Realimenta o efeito, para um som metálico, parecido com flanger. |
| **Mix**           | 0 – 100%         | 50%    | Nível do efeito.                                                 |

## Saturação

Adiciona calor e aspereza empurrando o sinal para a distorção.

| Controle  | Faixa de valores      | Padrão | O que faz                                                                               |
| --------- | --------------------- | ------ | --------------------------------------------------------------------------------------- |
| **Drive** | 0 – 36 dB             | 6 dB   | A força com que o sinal é empurrado.                                                    |
| **Tipo**  | Suave, Forte, Válvula | Suave  | Caráter: **Suave** é delicado, **Forte** é agressivo, **Válvula** é quente e irregular. |
| **Tom**   | 1 kHz – 20 kHz        | 20 kHz | Atenua os agudos ásperos.                                                               |
| **Saída** | −24 – +12 dB          | 0 dB   | Nível depois da saturação (o drive deixa tudo mais alto).                               |
| **Mix**   | 0 – 100%              | 100%   | Mistura com o sinal limpo.                                                              |

## Utilitário

Ferramentas simples de nível e estéreo.

| Controle       | Faixa de valores   | Padrão    | O que faz                                                |
| -------------- | ------------------ | --------- | -------------------------------------------------------- |
| **Ganho**      | −60 – +24 dB       | 0 dB      | Mudança de nível.                                        |
| **Balanço**    | esquerda – direita | centro    | Balanço esquerda/direita.                                |
| **Inverter E** | ligado / desligado | desligado | Inverte a polaridade do canal esquerdo.                  |
| **Inverter D** | ligado / desligado | desligado | Inverte a polaridade do canal direito.                   |
| **Mono**       | ligado / desligado | desligado | Soma os canais em mono (útil para conferir uma mixagem). |
