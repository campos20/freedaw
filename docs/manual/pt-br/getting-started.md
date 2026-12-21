# Primeiros passos

## Web ou desktop?

O FreeDAW tem duas edições, com os mesmos recursos e o mesmo formato de projeto.

|                        | Edição web                                                            | Edição desktop                                                                         |
| ---------------------- | --------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| Instalação             | Nenhuma: abra o [aplicativo web](https://campos20.github.io/freedaw/) | Baixe: veja [Instalar o FreeDAW](install.md)                                           |
| Funciona em            | Navegadores baseados em Chromium (Chrome, Edge, Brave…)               | Windows, macOS, Linux                                                                  |
| Interfaces de áudio    | Até dois canais de entrada; o navegador adiciona alguma latência      | Todos os canais, menor latência (WASAPI no Windows, CoreAudio no macOS, ALSA no Linux) |
| Onde ficam os projetos | Dentro do navegador, neste computador                                 | Na pasta de dados do aplicativo                                                        |

Comece pela edição web para experimentar o FreeDAW. Escolha a edição desktop para gravar a sério
com uma interface multicanal ou quando precisar da menor latência possível.

> A edição web foi feita para navegadores baseados em Chromium. Outros navegadores podem não
> oferecer todos os recursos de que ela precisa.

## Seu primeiro projeto em cinco minutos

Quando o FreeDAW abre pela primeira vez, ele cria um projeto vazio chamado **Sem título**.

![Um projeto vazio](../images/pt-BR/first-launch.png)

1. **Dê um nome.** Clique em **Sem título** no canto superior esquerdo, digite um nome no campo
   **Nome** e pressione Enter. Veja [Projetos](projects.md).
2. **Traga áudio.** Arraste arquivos de áudio do seu computador para a linha do tempo ou clique em
   **Importar…**. Cada arquivo vira um clipe em sua própria faixa. Arquivos WAV, FLAC, MP3, OGG e
   M4A são suportados.
3. **Toque.** Pressione a barra de espaço ou clique em ▶. Pressione Espaço de novo para parar.
4. **Edite.** Arraste os clipes para movê-los e arraste suas bordas para cortá-los. Veja
   [Importar e editar áudio](editing.md).
5. **Mixe.** Clique em **Mixer** (ou pressione X) para ajustar os níveis e adicionar efeitos. Veja
   [Mixer](mixer.md).
6. **Afine uma voz.** Clique duas vezes em um clipe de voz para abri-lo no [Tune](tune.md).

Não existe botão Salvar: o FreeDAW salva cada alteração automaticamente. A barra de status, embaixo,
mostra **Todas as alterações salvas** quando seu trabalho está guardado.

## Mantendo-se atualizado

Clique em ⓘ na barra de ferramentas para ver sua versão e verificar atualizações. A janela também
traz um link para este manual.

![A janela Sobre o FreeDAW](../images/pt-BR/about.png)

- **Edição web:** quando sair uma versão nova, recarregue a página.
- **Edição desktop:** clique em **Baixar** para obter a versão nova na página de versões.

## Próximos passos

- Faça o [tour pela interface](interface.md).
- Configure seu microfone ou interface de áudio e [grave](recording.md).
