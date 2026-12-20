# Projetos

Um projeto guarda suas faixas, clipes, mixagem, automação e edições do Tune, além dos arquivos de
áudio que eles usam.

## Salvar

O FreeDAW salva automaticamente, um instante depois de cada alteração. A barra de status mostra:

| Status                         | Significado                                                                                                |
| ------------------------------ | ---------------------------------------------------------------------------------------------------------- |
| **Todas as alterações salvas** | Tudo está guardado.                                                                                        |
| **Alterações não salvas**      | Um salvamento está para acontecer.                                                                         |
| **Salvando…**                  | Gravando agora.                                                                                            |
| **Falha ao salvar**            | Algo deu errado; uma mensagem de erro explica o quê. Seu trabalho continua aberto, então tente exportá-lo. |

As alterações também são salvas quando você troca de projeto ou fecha a aba do navegador.

## O menu do projeto

Clique no nome do projeto, no canto superior esquerdo.

![O menu do projeto](../images/pt-BR/project-menu.png)

- **Nome**: digite um nome novo e pressione Enter.
- **Novo projeto**: começa um projeto vazio. O atual continua na lista.
- **Importar .freedaw…**: abre um arquivo de projeto (veja abaixo) como um projeto novo.
- **Exportar .freedaw…**: salva o projeto atual, com seu áudio, em um único arquivo.
- **Projetos recentes**: clique em um para abri-lo. Passe o mouse sobre um nome para ver quando ele
  foi salvo pela última vez. O ✕ ao lado de um projeto o exclui junto com seu áudio, depois de
  pedir confirmação. Isso não pode ser desfeito.

## Onde os projetos ficam guardados

- **Edição web:** dentro do navegador, neste computador, só para este site. Limpar os dados do site
  do FreeDAW no navegador apaga seus projetos, e eles não acompanham você em outro navegador ou
  computador.
- **Edição desktop:** na pasta de dados do aplicativo, no seu computador.

## Backup e compartilhamento

Use **Exportar .freedaw…** para salvar um arquivo de projeto que você pode guardar como backup,
enviar para alguém ou levar entre as edições web e desktop. Um arquivo `.freedaw` contém o projeto
e todo o seu áudio, então pode ser grande. **Importar .freedaw…** o abre como um projeto novo;
nunca substitui um projeto existente.

> Exporte seus projetos importantes com regularidade, principalmente na edição web.

Arquivos de projeto de antes de o FreeDAW mudar de nome (`.tessera`) ainda podem ser importados.
