# Instalar o FreeDAW

A **edição web** não precisa de instalação: abra o [FreeDAW no navegador](https://campos20.github.io/freedaw/)
(Chrome, Edge, Brave ou outro navegador baseado em Chromium). O resto desta página trata da
**edição desktop**. Veja [Web ou desktop?](getting-started.md#web-ou-desktop) para escolher.

Estes links sempre baixam a versão mais recente. Todos os arquivos, inclusive de versões
anteriores, estão na [página de versões](https://github.com/campos20/freedaw/releases).

## macOS

Requer macOS 10.13 ou mais novo. Um único download funciona tanto em Macs com Apple Silicon (M1 ou
mais novo) quanto em Macs com Intel.

**[Baixar para Mac](https://github.com/campos20/freedaw/releases/latest/download/FreeDAW-mac.dmg)**

1. Abra o arquivo `FreeDAW-mac.dmg` baixado.
2. Arraste o **FreeDAW** para **Aplicativos**.
3. Abra o FreeDAW a partir de Aplicativos.

Se o macOS disser que o FreeDAW **está danificado** ou **não pode ser aberto**, abra o Terminal
(Aplicativos → Utilitários) e cole:

```sh
xattr -cr /Applications/FreeDAW.app
```

Depois abra o FreeDAW de novo. Se ainda estiver bloqueado, vá em **Ajustes do Sistema →
Privacidade e Segurança**, role a tela para baixo e clique em **Abrir Mesmo Assim**.

Na primeira vez que o FreeDAW abrir sua entrada de áudio, o macOS pergunta se o FreeDAW pode usar o microfone:
clique em **Permitir**. Se você clicou em **Não Permitir**, ative o FreeDAW em **Ajustes do Sistema
→ Privacidade e Segurança → Microfone**.

## Windows

Requer Windows 10 ou 11 de 64 bits.

**[Baixar para Windows](https://github.com/campos20/freedaw/releases/latest/download/FreeDAW-windows.exe)**

1. Execute o `FreeDAW-windows.exe` baixado e siga o instalador.
2. Abra o FreeDAW pelo menu Iniciar.

Se aparecer **O Windows protegeu o computador**, clique em **Mais informações** e depois em
**Executar assim mesmo**.

Também há um [pacote .msi](https://github.com/campos20/freedaw/releases/latest/download/FreeDAW-windows.msi),
para instalar em computadores gerenciados.

## Linux

Requer Linux de 64 bits (x86-64), por exemplo Ubuntu 22.04, Debian 12, Fedora 38 ou mais novos.

**[Baixar para Linux (AppImage)](https://github.com/campos20/freedaw/releases/latest/download/FreeDAW-linux.AppImage)**

O AppImage funciona na maioria das distribuições sem instalar nada:

1. Torne o arquivo baixado executável: no gerenciador de arquivos, abra as **Propriedades** dele e
   permita executá-lo como programa, ou rode `chmod +x FreeDAW-linux.AppImage` em um terminal.
2. Clique duas vezes nele para abrir o FreeDAW.

Se ele não abrir, seu sistema pode precisar do FUSE 2 (no Ubuntu: `sudo apt install libfuse2`).

Ou instale um pacote, que adiciona o FreeDAW ao menu de aplicativos:

- **Debian, Ubuntu e derivados:**
  [FreeDAW-linux.deb](https://github.com/campos20/freedaw/releases/latest/download/FreeDAW-linux.deb),
  depois `sudo apt install ./FreeDAW-linux.deb`
- **Fedora, openSUSE e derivados:**
  [FreeDAW-linux.rpm](https://github.com/campos20/freedaw/releases/latest/download/FreeDAW-linux.rpm),
  depois `sudo dnf install ./FreeDAW-linux.rpm` (no openSUSE, `sudo zypper install`)

## Por que aparecem avisos?

O macOS e o Windows avisam sobre programas que não têm um certificado pago da Apple ou da
Microsoft, e os do FreeDAW ainda não têm. O código-fonte é público no
[GitHub](https://github.com/campos20/freedaw), e todos os instaladores são gerados a partir dele
pelos servidores do GitHub.

## Verificar um download

Cada instalador vem com um registro assinado (uma _atestação_) do build no GitHub que o gerou, e
de qual versão do código-fonte. Para conferir se um arquivo que você baixou é esse instalador, sem
alterações, instale o [GitHub CLI](https://cli.github.com/) e rode, na pasta onde o baixou:

```sh
gh attestation verify FreeDAW-mac.dmg --repo campos20/freedaw
```

Use o nome do arquivo que você baixou. **Verification succeeded** significa que o arquivo é
exatamente o que o GitHub gerou. Os instaladores das versões até a 0.4.0 não têm atestação.

## Atualizar

Clique em ⓘ na barra de ferramentas para ver sua versão. Quando sair uma nova, clique em
**Baixar** e instale por cima da antiga. Seus projetos e configurações são mantidos.

## Desinstalar

- **macOS:** arraste o FreeDAW de Aplicativos para o Lixo.
- **Windows:** **Configurações → Aplicativos → Aplicativos instalados**, depois FreeDAW →
  **Desinstalar**.
- **Linux:** apague o AppImage, ou remova o pacote do FreeDAW com o seu gerenciador de pacotes.

Desinstalar mantém seus projetos, que ficam na pasta de dados do aplicativo (a não ser que você
escolha apagar os dados do aplicativo no desinstalador do Windows). Antes de desinstalar de vez,
[exporte](projects.md#backup-e-compartilhamento) os projetos que quiser guardar.
