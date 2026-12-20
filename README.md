<p align="center"><img src="docs/icone.png" width="120" alt="Ícone do Pomar: uma árvore ao pôr do sol sobre um campo de brotos"></p>

# Pomar

Hábitos, treino, casa e dinheiro em um programa de computador **leve**, feito para rodar em PCs fracos. Funciona **sem internet**, **sem conta** e guarda **tudo só no seu computador**.

> O nome vem da ideia de um pomar: você planta hábitos pequenos, cuida um pouco todo dia e, com o tempo, colhe.

Só para **Windows** (por enquanto). Escrito em Rust, sem navegador embutido e sem nada rodando em segundo plano.

## Baixar

Na página de [Releases](../../releases), baixe o `pomar-windows-x64.exe` e abra. Não precisa instalar.

O programa não é assinado digitalmente, então o Windows pode avisar "app desconhecido". Clique em **Mais informações → Executar assim mesmo**. Para conferir o arquivo, compare o código com o do `SHA256SUMS.txt` da release.

## O que já tem

| Tela | O que faz |
|---|---|
| **Hoje** | Próxima melhor ação (o app sugere o que fazer agora), hábitos por dia da semana, água, humor, sono e as tarefas da Casa que vencem hoje |
| **Treino** | Resumo dos últimos 7 dias, cronômetro de descanso entre séries, plano de 8 semanas (calistenia em casa ou academia) com fases e acompanhamento por semana, treino livre |
| **Casa** | Tarefas que se repetem (a cada N dias): marcar, desfazer, adiar, sugestões prontas |
| **Dinheiro** | Saldo do mês, lançamentos, Kakebo |
| **Perfil** | Onde ficam seus dados, backup e restauração |

Ainda vêm: Metas, Semana, Leitura, Bem-estar, Cartão e Investir. Notificações com o programa fechado ainda não existem.

## Seus dados

- Ficam em um arquivo `dados.json`: `%APPDATA%\Pomar\` no Windows (`~/.local/share/pomar/` no Linux). Para outro lugar (ex.: pendrive), defina a variável `POMAR_DIR`.
- Nada sai do computador: o programa não usa a internet.
- **Faça backup** em Perfil → Backup. Apagar a pasta apaga tudo.
- O backup também lê arquivos de versões antigas do Pomar (protótipo em HTML). Campos que o programa ainda não entende são preservados.

## Avisos

- O plano de treino e as dicas são gerais, para adultos saudáveis, e não substituem um profissional. Dor aguda ou lesão: pare e procure ajuda.
- A parte de dinheiro é um caderno de contas, não é consultoria financeira.
- Fontes e limites: [docs/FONTES.md](docs/FONTES.md). Várias citações ainda não foram conferidas na origem.
- Medido no Linux: programa de cerca de 5 MB e uso de memória em torno de 110 MB em renderização por software. **Não foi testado em PCs fracos de verdade nem no Windows** antes da primeira release.

## Para quem quer mexer

```bash
cargo test -p pomar-core        # testes do núcleo
cargo run --release -p pomar    # abre o app
```

- `core/` (**pomar-core**): dados, validação, contas, regras de Casa e Treino. Sem interface, só com `serde`. É a parte testada.
- `app/` (**pomar**): interface com [egui](https://github.com/emilk/egui), com backend OpenGL (funciona com placas antigas).
- Como publicar uma versão: [docs/LANCAMENTOS.md](docs/LANCAMENTOS.md). Como contribuir: [CONTRIBUTING.md](CONTRIBUTING.md).

Licença: [MIT](LICENSE).
