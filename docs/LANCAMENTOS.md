# Como publicar uma release (versão para baixar)

O fluxo `.github/workflows/build.yml` compila o Pomar para Windows, roda os testes e cria a release sozinho.

## Passo a passo

1. Aumente o número em `Cargo.toml` (linha `version`, por exemplo de `0.2.0` para `0.3.0`). Pode editar pelo site: abra o arquivo, clique no lápis e salve com **Commit changes**.
2. Anote o que mudou no `CHANGELOG.md`.
3. Abra a aba **Actions**. A execução **build** leva de 5 a 15 minutos.
4. Quando ficar verde, aparece em **Releases** a versão nova (`v0.3.0`, marcada como pré-lançamento) com:
   - `pomar-windows-x64.exe`
   - `SHA256SUMS.txt` (para conferir se o download não foi alterado)

Se a versão em `Cargo.toml` não mudou, o fluxo só compila e testa e **não** cria release nova ("A release vX já existe, nada a fazer"). Os arquivos de qualquer execução ficam em *Artifacts*, no fim da página da execução. Mudanças só em arquivos `.md`, `docs/` ou `LICENSE` não disparam o fluxo.

## Se der errado

- **Vermelho**: abra a execução, clique no passo que tem o X e copie o texto do erro.
- **Testar sem lançar nada**: **Actions → build → Run workflow**. Nenhuma release é criada em execuções manuais.
- **Refazer uma release**: apague a release e a tag dela em **Releases** e rode de novo (**Re-run all jobs**).
- Quando o desktop estiver estável, tire o "pré-lançamento" editando `--prerelease` no `build.yml`.

## Observações

- Só há versão para Windows. Linux e macOS dá para compilar à mão com `cargo build --release -p pomar`.
- O programa não é assinado digitalmente, então o SmartScreen do Windows avisa "app desconhecido".
- Este fluxo ainda não foi executado no GitHub. O app compila e testa no Linux, mas o Windows só será testado na primeira execução.
