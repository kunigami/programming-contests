## Setup

```
rustup toolchain install nightly
```

Run a specific problem:

```
cargo +nightly run --bin p<xx> -- --file resources/<xx>-small|large.txt
```

Hard mode:

```
cargo +nightly run --bin p<xx> -- --file resources/<xx>-small|large.txt --hard
```

## Testing

```
cargo +nightly test
```

For a specific file:

```
cargo +nightly test --bin p05
```