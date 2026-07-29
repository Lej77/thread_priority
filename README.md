# thread_priority

<!-- Badge style inspired by https://github.com/dnaka91/advent-of-code/blob/de37024ba3b385694e14f79c849370c0f605f054/README.md -->

<!-- [![Build Status][build-img]][build-url] -->
[![Documentation][doc-img]][doc-url]

<!--
[build-img]: https://img.shields.io/github/actions/workflow/status/Lej77/thread_priority/ci.yml?branch=main&style=for-the-badge
[build-url]: https://github.com/Lej77/thread_priority/actions/workflows/ci.yml
 -->
<!-- https://shields.io/badges/static-badge -->
[doc-img]: https://img.shields.io/badge/docs.rs-thread_priority-4d76ae?style=for-the-badge
[doc-url]: https://lej77.github.io/thread_priority

<!-- cargo-rdme start -->

Set process and thread priority for Windows.

On non-Windows platforms the API will still compile but all functions will
return errors, specifically they will return
[`PriorityError::OSNotSupported`](https://lej77.github.io/thread_priority//thread_priority/result/enum.PriorityError.html#variant.OSNotSupported).

<!-- cargo-rdme end -->

## License

This project is released under either:

- [MIT License](./LICENSE-MIT)
- [Apache License (Version 2.0)](./LICENSE-APACHE)

at your choosing.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
