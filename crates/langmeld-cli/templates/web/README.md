# {{Name}} on the web

`src/lib.rs` exports `check`, `compile` and `LanguageServer`. `www` is a playground that
uses them.

```sh
bash build.sh                    # needs wasm-pack
python3 -m http.server -d www    # or any static file server
```

`www/pkg` is an npm package with TypeScript types. `www/worker.js` is the language
server's entry as a web worker. `www/config.js` holds the program the page opens with.
