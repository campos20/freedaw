# Importar e editar áudio

## Importar

- **Arraste e solte** arquivos de áudio na linha do tempo. Solte sobre uma faixa para colocar o
  arquivo nela, no ponto onde você soltou; solte abaixo das faixas para criar uma faixa nova para
  cada arquivo.
- Ou clique em **Importar…** no canto superior esquerdo: cada arquivo vai para uma faixa nova, no
  início do projeto.

Formatos suportados: WAV, FLAC, MP3, OGG Vorbis e M4A/AAC. O FreeDAW guarda uma cópia de cada
arquivo importado dentro do projeto, então mover ou apagar o original depois não tem problema.

## Clipes

Um clipe é um trecho de áudio em uma faixa. Clique em um clipe para selecioná-lo; Shift + clique
adiciona ou remove clipes da seleção. Clique em uma parte vazia de uma trilha para limpar a seleção
e levar o cursor de reprodução até lá.

![As partes de um clipe](../images/pt-BR/clip.png)

| #   | Arraste…                        | Para                                                                               |
| --- | ------------------------------- | ---------------------------------------------------------------------------------- |
| 1   | o meio do clipe                 | movê-lo, inclusive para outra faixa. Todos os clipes selecionados se movem juntos. |
| 2   | a borda esquerda                | cortar o início (revelar ou esconder áudio).                                       |
| 3   | a borda direita                 | cortar o fim.                                                                      |
| 4   | o canto superior esquerdo       | criar um fade-in.                                                                  |
| 5   | o canto superior direito        | criar um fade-out.                                                                 |
| 1   | para cima ou para baixo com Alt | mudar o volume (ganho) do clipe.                                                   |

O ponteiro do mouse muda de forma para mostrar o que o arraste vai fazer. Pressione Escape durante
um arraste para cancelá-lo.

**Ajuste à grade.** Com 🧲 **Ajustar à grade** ligado (N), movimentos, cortes e cliques que movem o
cursor de reprodução (na régua ou em uma parte vazia de uma trilha) se alinham às linhas da grade
que você vê, então aumentar o zoom deixa a grade mais fina. Segure ⌘/Ctrl ao arrastar ou clicar
para posicionar livremente.

### Outros comandos de clipe

| Comando          | Como                                                                                                                                                                           |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Dividir          | Coloque o cursor de reprodução onde quer cortar e pressione S, ou clique em ✂ na barra de ferramentas. Divide os clipes selecionados, ou todos os clipes da faixa selecionada. |
| Duplicar         | ⌘/Ctrl + D, ou ⧉ na barra de ferramentas, duplica os clipes selecionados.                                                                                                      |
| Excluir          | Delete ou Backspace, ou 🗑 na barra de ferramentas.                                                                                                                             |
| Selecionar tudo  | ⌘/Ctrl + A.                                                                                                                                                                    |
| Limpar a seleção | Escape.                                                                                                                                                                        |
| Abrir no Tune    | Clique duas vezes no clipe. Veja [Tune](tune.md).                                                                                                                              |

## Desfazer e refazer

Toda edição pode ser desfeita: ⌘/Ctrl + Z desfaz, ⇧ Shift + ⌘/Ctrl + Z (ou ⌘/Ctrl + Y) refaz, ou use
os botões ↶ e ↷ na barra de ferramentas. Um arraste inteiro conta como um passo. O histórico de
desfazer dura até você fechar ou trocar de projeto.

## Faixas

- **Adicione** uma faixa com **+ Faixa**. Ela aparece abaixo da faixa selecionada.
- **Renomeie** uma faixa clicando duas vezes no nome dela.
- **Mude a cor** clicando na faixa colorida da borda esquerda.
- **Reordene** as faixas arrastando uma parte vazia do cabeçalho para cima ou para baixo.
- **Volume e pan:** os dois controles deslizantes do cabeçalho. Clique duas vezes no pan para
  centralizá-lo.
- **M** silencia a faixa (mudo); **S** a coloca em solo (só as faixas em solo tocam).
- **Exclua** uma faixa pelo menu ⋯, ou selecione-a e pressione Delete quando nenhum clipe estiver
  selecionado.

O menu ⋯ também guarda a [entrada de gravação](recording.md#escolhendo-a-entrada) e a
[automação](automation.md) da faixa.
