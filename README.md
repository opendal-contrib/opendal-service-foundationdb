# opendal-service-foundationdb

[![CI](https://github.com/opendal-contrib/opendal-service-foundationdb/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-service-foundationdb/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/opendal-service-foundationdb.svg)](https://crates.io/crates/opendal-service-foundationdb)
[![docs.rs](https://docs.rs/opendal-service-foundationdb/badge.svg)](https://docs.rs/opendal-service-foundationdb)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-service-foundationdb/blob/main/LICENSE)

`opendal-service-foundationdb` provides a key-value storage backend backed by
FoundationDB for applications built with Apache OpenDAL™.

> **Note:** `opendal-service-foundationdb` is independently developed and released,
> and is community-maintained by the `opendal-contrib` community outside the
> Apache Software Foundation (ASF). It is derived from Apache OpenDAL.
>
> The Apache OpenDAL PMC does not maintain, audit, endorse, provide user support, or handle security/CVE reports for this project.
>
> Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software
> Foundation.

## Compatibility

| `opendal-service-foundationdb` | `opendal-core` | Minimum Rust |
| :--- | :--- | :--- |
| 0.60.0 | 0.60.0 | 1.95 |

## Installation

Add the split crates directly:

```shell
cargo add opendal-core opendal-service-foundationdb
```

## Usage

Pass a configured `Foundationdb` builder to `Operator::new`:

```rust
use opendal_core::{Operator, Result};
use opendal_service_foundationdb::Foundationdb;

fn build_operator() -> Result<Operator> {
    let builder = Foundationdb::default()
        .config_path("/path/to/fdb.cluster")
        .root("/opendal/");
    Operator::new(builder)
}
```

### URI construction

Call `register_foundationdb_service(OperatorRegistry::get())` to register the
`foundationdb` scheme before using `Operator::from_uri` or `Operator::via_iter`.
Direct construction with `Operator::new` does not require registration.

```rust
use opendal_core::{Operator, OperatorRegistry, Result};
use opendal_service_foundationdb::register_foundationdb_service;

fn build_from_uri() -> Result<Operator> {
    register_foundationdb_service(OperatorRegistry::get());
    Operator::from_uri("foundationdb:///path/to/fdb.cluster?root=opendal")
}
```

The URI path is the FoundationDB cluster file path, and the `root` query option
sets the operator root. A host other than `localhost` (case-insensitive) is
rejected unless `config_path` is supplied as an option. `localhost` is accepted
without `config_path`. Without a `config_path` option or URI path, the builder
uses the client's default cluster file.

## Testing

Run the unit and doc tests with:

```shell
cargo test
```

The ignored live test in `tests/live.rs` exercises write, overwrite, stat,
range reads, empty values, and delete against a real FoundationDB cluster. On
Linux x86_64, the fixture script downloads the checksum-verified FoundationDB
7.3.69 `libfdb_c.x86_64.so`, `fdbserver.x86_64`, and `fdbcli.x86_64` release
artifacts into a temporary directory, starts an isolated single-node memory
cluster on a random loopback port with job-local cluster file, data, and logs,
and runs the ignored test:

```shell
./scripts/test-foundationdb.sh
```

The script exports `FDB_CLIENT_LIB_PATH`, `LD_LIBRARY_PATH`, and
`LIBRARY_PATH` for the job-local client library,
`OPENDAL_FOUNDATIONDB_CONFIG_PATH` for the cluster file, and
`OPENDAL_FOUNDATIONDB_ROOT=opendal-live`. Each `fdbcli` call and the live
test command (900 seconds by default, including compilation) have finite
waits so a lost cluster cannot hang cleanup;
`OPENDAL_FOUNDATIONDB_FDBCLI_TIMEOUT` and `OPENDAL_FOUNDATIONDB_TEST_TIMEOUT`
override the defaults. The script stops the server and removes all temporary
files on exit. It does not use `/etc/foundationdb`, a system service, or
external credentials.

To run the ignored test against another disposable cluster, set
`OPENDAL_FOUNDATIONDB_CONFIG_PATH` to its cluster file and optionally
`OPENDAL_FOUNDATIONDB_ROOT` (defaults to `/`). A FoundationDB 7.3 client
library must be available when building and running tests, either installed
system-wide or through `FDB_CLIENT_LIB_PATH` and `LD_LIBRARY_PATH`.

## Documentation

- [opendal-service-foundationdb on crates.io](https://crates.io/crates/opendal-service-foundationdb)
- [Rust API documentation](https://docs.rs/opendal-service-foundationdb)
- [`opendal-core` 0.60 API documentation](https://docs.rs/opendal-core/0.60.0/opendal_core/)

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](https://github.com/opendal-contrib/opendal-service-foundationdb/blob/main/LICENSE) and [NOTICE](https://github.com/opendal-contrib/opendal-service-foundationdb/blob/main/NOTICE).
