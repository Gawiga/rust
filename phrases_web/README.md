# Frases Guardadas

Aplicação web simples em Rust para criar, consultar, editar e apagar frases. Os dados ficam em `phrases.db` no diretório de execução.

## Executar

```sh
rustup run 1.85.1 cargo run --manifest-path phrases_web/Cargo.toml
```

Abra http://127.0.0.1:3000. Para escolher outro arquivo SQLite, defina `DATABASE_URL`, por exemplo `sqlite:/tmp/minhas-frases.db?mode=rwc`.

## API

- `GET /api/phrases`: lista as frases
- `POST /api/phrases`: cria com JSON `{"content":"..."}`
- `PUT /api/phrases/{id}`: atualiza com JSON `{"content":"..."}`
- `DELETE /api/phrases/{id}`: apaga a frase

O texto é obrigatório e aceita até 500 caracteres.