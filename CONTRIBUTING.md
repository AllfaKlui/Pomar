# Contribuindo

Projeto pessoal em Rust. Sugestões e correções são bem-vindas pelas Issues.

## Rodar

```bash
cargo test -p pomar-core        # testes do núcleo
cargo run --release -p pomar    # abre o app
```

No Linux pode ser preciso instalar `libxkbcommon-dev` e `libgl1-mesa-dev`. O alvo oficial é o Windows.

## Regras

- **Regra nova de conta ou de dados** vai no `core/` (sem interface) com um teste em `core/tests/unidade.rs`. A interface (`app/`) só desenha e chama o núcleo.
- `core/tests/referencia.json` guarda casos capturados do protótipo original. Não precisa regenerar. Se um teste dele falhar, a conta mudou: confirme se foi de propósito.
- Textos de saúde e dinheiro: cite a fonte em `docs/FONTES.md`.
- O app não envia nada para a internet. Mantenha assim.
