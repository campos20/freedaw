# Solução de problemas

Os erros aparecem em vermelho na barra de status. Clique em um para dispensá-lo.

## Sem som

- **Edição web:** os navegadores só iniciam o áudio depois que você interage com a página. Clique em
  ▶ ou pressione Espaço. Se a barra de status mostrar **Áudio desligado**, o áudio ainda não
  começou.
- Confira o dispositivo de **Saída** em [Configurações](settings.md), se os faders da faixa e do
  master estão levantados e se nada está no mudo, ou em solo por engano.
- "Não foi possível iniciar o áudio": outro aplicativo pode estar usando o dispositivo com
  exclusividade, ou o dispositivo foi desconectado. Escolha-o de novo em Configurações e clique em
  **Aplicar**.

## Cliques, estalos ou falhas

A barra de status mostra quantas **falhas de áudio** aconteceram desde que o dispositivo foi
aberto.

- **Desktop:** aumente o **Tamanho do buffer** em Configurações.
- Feche outros aplicativos pesados e abas do navegador.
- Use menos efeitos, ou grave menos faixas ao mesmo tempo.

## Problemas de gravação

| Mensagem ou sintoma                               | O que fazer                                                                                                                                                                              |
| ------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| "Arme uma faixa (●) antes de gravar."             | Clique primeiro no botão ● de uma faixa.                                                                                                                                                 |
| "Nenhuma entrada de áudio disponível."            | Escolha uma **Entrada** em Configurações. Na edição web, permita o acesso ao microfone quando o navegador pedir (confira as permissões do site na barra de endereço se você o bloqueou). |
| O medidor da entrada não se mexe                  | Confira a **Entrada** da faixa no menu ⋯ dela e o botão de ganho da sua interface.                                                                                                       |
| "Pare a gravação antes de trocar de dispositivo." | Pare e depois mude as configurações.                                                                                                                                                     |
| "A gravação atrasou e houve perda de áudio…"      | Aumente o tamanho do buffer ou grave menos faixas. O take é mantido, mas tem uma lacuna.                                                                                                 |
| As gravações estão fora de tempo com o clique     | [Calibre a latência](recording.md#calibração-de-latência).                                                                                                                               |
| "Nenhum clique foi detectado…" (calibração)       | Confira se o cabo de loopback vai de uma saída até a **Entrada de loopback** selecionada e aumente o volume da saída.                                                                    |
| Só dois canais de entrada no navegador            | Uma limitação do navegador. Use a edição desktop para mais canais.                                                                                                                       |

## Importação e projetos

| Mensagem ou sintoma          | O que fazer                                                                                                                                                                                   |
| ---------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Um arquivo não é importado   | Use WAV, FLAC, MP3, OGG ou M4A. Algumas variantes raras desses formatos podem não ser suportadas; converta o arquivo para WAV.                                                                |
| "Áudio ausente …"            | Um arquivo de áudio do projeto não pôde ser lido. Importe o arquivo de novo, ou importe um arquivo `.freedaw` de backup.                                                                      |
| "Não foi possível salvar: …" | Na edição web, o navegador pode estar sem espaço de armazenamento: exclua projetos antigos ou libere espaço em disco. Exporte o projeto para guardar uma cópia.                               |
| Os projetos sumiram (web)    | Os dados do site foram apagados no navegador, ou você está usando outro navegador ou perfil. Os projetos ficam guardados por navegador; restaure a partir de um arquivo `.freedaw` exportado. |

## Tune

- **As notas parecem erradas ou estão faltando:** o Tune funciona com uma voz ou instrumento
  tocando uma nota por vez. Gravações com acordes, muito reverb ou ruído de fundo são mal
  analisadas.
- **"O Tune não conseguiu analisar…" ou "O Tune não conseguiu renderizar…":** feche e abra o clipe
  no Tune de novo. Se continuar acontecendo, relate o problema.
- **As edições soam artificiais:** diminua o **Centro da afinação** e o **Vibrato** na correção
  automática e use o A/B para comparar.

## Ainda com problemas?

[Abra uma issue](https://github.com/campos20/freedaw/issues) descrevendo o que você fez, o que
esperava e o que aconteceu. Inclua a versão do FreeDAW (ⓘ **Sobre o FreeDAW**) e, para problemas
de áudio, a seção **Status** das Configurações.
