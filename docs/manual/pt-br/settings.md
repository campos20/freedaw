# Configurações

Clique em ⚙ na barra de ferramentas.

![A janela de Configurações](../images/pt-BR/settings.png)

## Geral

**Idioma** define o idioma da interface. **Padrão do sistema** segue o idioma do seu navegador ou
computador quando o FreeDAW o suporta, e inglês caso contrário. A mudança vale na hora.

O FreeDAW está disponível em inglês e português do Brasil. Para adicionar o seu idioma, veja
[Traduzindo o FreeDAW](https://github.com/campos20/freedaw/blob/main/packages/ui/src/i18n/README.md)
(em inglês).

## Dispositivos

Escolha os dispositivos e clique em **Aplicar**.

| Ajuste                 | O que faz                                                                                                                                                            |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Driver**             | Só no desktop: o sistema de áudio (por exemplo ASIO ou WASAPI no Windows, CoreAudio no macOS, ALSA ou JACK no Linux).                                                |
| **Saída**              | Onde você ouve o FreeDAW.                                                                                                                                            |
| **Entrada**            | O microfone ou a interface de onde gravar. **Nenhuma** desliga a gravação.                                                                                           |
| **Taxa de amostragem** | Só no desktop: qualidade do áudio em amostras por segundo. 44,1 ou 48 kHz servem para a maioria dos trabalhos.                                                       |
| **Tamanho do buffer**  | Só no desktop: quanto áudio é processado de cada vez. Menor responde mais rápido (menos latência), mas exige mais do computador; aumente se ouvir estalos ou falhas. |

Na edição web, o navegador decide a taxa de amostragem e o tamanho do buffer, e pode usar no máximo
dois canais de entrada de uma interface. Para gravação multicanal ou drivers de baixa latência, use
a edição desktop.

As configurações ficam guardadas. A edição desktop reabre seus dispositivos ao iniciar; a edição
web abre a entrada na primeira vez que você arma uma faixa.

## Compensação de latência

Mostra o atraso pelo qual o FreeDAW corrige as gravações e se a compensação foi **calibrada** ou é
**estimada**. Veja [Calibração de latência](recording.md#calibração-de-latência).

## Status

Detalhes técnicos sobre o motor de áudio, úteis ao relatar um problema. **dropouts** conta as
interrupções no áudio desde que o dispositivo foi aberto.
