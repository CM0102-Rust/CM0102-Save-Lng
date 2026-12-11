# Idioma do save do CM 01/02

*[English version](README.md)*

Põe de volta os arquivos de idioma (`.lng`) num save do **Championship Manager 01/02 (3.9.68)** que os perdeu.

## O problema

Um save normal leva todos os arquivos de idioma (`eng.lng`, `fra.lng`, `ger.lng`...), com os nomes traduzidos de clubes, nações e competições. Se um save os perde (por exemplo, quando foi gravado sem os arquivos temporários do jogo), o jogo não acha arquivo de idioma na carga: a carreira abre em **inglês** e a opção de idioma fica **bloqueada**.

Os arquivos têm de ser **os seus**, os da pasta `Data` do jogo com que a carreira começou: o jogo confere se as contagens deles batem com a base dentro do save. Arquivos de outra base dão **"v3.9.68 Database..cpp 7784"** e o jogo fica em inglês.

## Download

Baixe o **`embed_lng.exe`** na página de [Releases](../../releases). É um arquivo só, de uns 290 KB: não precisa instalar nada.

## Uso

1. Ponha o `embed_lng.exe` na pasta do jogo, ao lado do `cm0102.exe` (a que tem a pasta `Data`).
2. Arraste o seu `.sav` sobre o `embed_lng.exe`.
3. Ele acrescenta todo `Data\*.lng` que faltar no save e grava um `<nome>_lng.sav` novo ao lado do save. **O seu save não muda.**
4. Carregue o save novo no jogo.

Também dá para rodar na linha de comando: `embed_lng.exe SAVE.sav [ARQUIVO.lng ...]`. Sem `.lng` na linha de comando, ele usa os `Data\*.lng` ao lado do exe e, depois, ao lado do save.

## Sem a ferramenta

O próprio jogo faz o mesmo: carregue o save, copie **todos** os `.lng` da sua pasta `Data` (inclusive o `eng.lng`) para a pasta do jogo, ao lado do `cm0102.exe`, e depois salve, saia e carregue de novo. Copie depois de carregar, porque carregar um save apaga esses arquivos de lá.

## Compilar

Rust, sem crates externos: `cargo build --release` (a biblioteca de C vai estática, então o exe não precisa de mais nada).

Feito com a ajuda de uma IA (Claude).
