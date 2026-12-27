# Changelog

## [0.7.0](https://github.com/TrogonStack/trogonstack-weaver-packages/compare/trogonstack-weaver-packages@v0.6.0...trogonstack-weaver-packages@v0.7.0) (2026-12-27)


### ⚠ BREAKING CHANGES

* require explicit span name template IDs in Go and Rust ([#92](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/92))
* remove span event methods from generated Go and Rust spans ([#90](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/90))
* avoid duplicate dependency enum exports in Effect TypeScript ([#88](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/88))

### Features

* Avoid duplicate dependency enum exports in Effect TypeScript ([#88](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/88)) ([527d805](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/527d8059ab143450201b07aee6363f0c3eafa64e))
* Generate typed spans for TypeScript and Effect ([#91](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/91)) ([b5c3d2b](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/b5c3d2bad879f14d2610b47f962117e2137e7dfe))
* Remove span event methods from generated Go and Rust spans ([#90](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/90)) ([2f92840](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/2f9284049f628f4b945f4e108d6ef5912a96cc9c))
* Require explicit span name template IDs in Go and Rust ([#92](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/92)) ([a3ba6a0](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/a3ba6a09053fff5433f30a3e13022b31d6a70db5))

## [0.6.0](https://github.com/TrogonStack/trogonstack-weaver-packages/compare/trogonstack-weaver-packages@v0.5.0...trogonstack-weaver-packages@v0.6.0) (2026-12-18)


### ⚠ BREAKING CHANGES

* keep Rust library instrumentation independent of the OpenTelemetry SDK ([#87](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/87))

### Features

* Keep Rust library instrumentation independent of the OpenTelemetry SDK ([#87](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/87)) ([6e45ab9](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/6e45ab99d207533cd18496220fc0b6244297f1f7))
* Preserve generated packages when regeneration fails ([#83](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/83)) ([63335ab](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/63335ab2aefee0f7f268384befc5077d7d0d0feb))


### Bug Fixes

* Fail incomplete Weaver test runs ([#79](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/79)) ([567dfb2](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/567dfb2038764bc2b3364d7311bb1cddbdba29db))
* Reject invalid Go span name templates during registry checks ([#80](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/80)) ([ebc3f0c](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/ebc3f0c083abd65f31ef0ae66c589c317f0a39ec))

## [0.5.0](https://github.com/TrogonStack/trogonstack-weaver-packages/compare/v0.4.0...v0.5.0) (2026-11-25)


### ⚠ BREAKING CHANGES

* **go,rust:** Put the span name pattern in name.templates. The name.note field is now documentation only, so a span that set its pattern there now takes a typed name.

### Features

* **go,rust:** Name spans from weaver name.templates ([#72](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/72)) ([8d15197](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/8d151977fa5620fd4cb9d91f0418afa47c0135b6))


### Bug Fixes

* **ci:** Give the Releaser key step its project ([#70](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/70)) ([d93fc34](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/d93fc34d5a5792e63a4a4ec73ef091ac1e383a0d))

## [0.4.0](https://github.com/TrogonStack/trogonstack-weaver-packages/compare/v0.3.0...v0.4.0) (2026-11-03)


### Features

* **k6:** Generate native TypeScript metric helpers ([#67](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/67)) ([7f6f04e](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/7f6f04eb06ba3432ed10bd59eeadd91445965ae3))

## [0.3.0](https://github.com/TrogonStack/trogonstack-weaver-packages/compare/v0.2.0...v0.3.0) (2026-11-01)


### Features

* **go:** Support typed batch observations ([#65](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/65)) ([c2f0b99](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/c2f0b9922e3c5342c448d047c11013a3003866f0))

## [0.2.0](https://github.com/TrogonStack/trogonstack-weaver-packages/compare/v0.1.7...v0.2.0) (2026-11-01)


### Features

* **go:** Let hot paths record a precomputed attribute set ([#63](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/63)) ([22ee649](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/22ee6493c199ade9415960c599683d1aec375808))
* **python:** Add typed metrics template package ([#61](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/61)) ([fc667b3](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/fc667b32a229b1f48e763fc50e6f51d6c92218bb))
* **typescript_effect:** Track time histograms and fill error.type from the Effect exit ([#58](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/58)) ([2b5f430](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/2b5f430bb4c4c0ae65711eda58435a2979c24dc7))
* **typescript:** Generate typed attributes and metrics on the OpenTelemetry JavaScript API ([#60](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/60)) ([1160f2e](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/1160f2e8331754b361adebb5107de626704b8f28))


### Bug Fixes

* **go:** Skip attribute work when the SDK disabled the instrument ([#62](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/62)) ([58c615a](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/58c615a2a6237c901688b97e3175e228b4ab9e48))

## [0.1.7](https://github.com/TrogonStack/trogonstack-weaver-packages/compare/v0.1.6...v0.1.7) (2026-10-26)


### Features

* Keep Effect metrics aligned with semantic conventions ([#55](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/55)) ([7d8a200](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/7d8a200829b65862ac6f76f7eda1a5ee730dcc18))

## [0.1.6](https://github.com/TrogonStack/trogonstack-weaver-packages/compare/v0.1.5...v0.1.6) (2026-10-20)


### Bug Fixes

* Inject OpenTelemetry providers instead of reading globals ([#53](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/53)) ([61114c3](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/61114c394ab994959301d86cb114ef9c2153309e))

## [0.1.5](https://github.com/TrogonStack/trogonstack-weaver-packages/compare/v0.1.4...v0.1.5) (2026-10-20)


### Bug Fixes

* **go:** Keep recording behind the generated typed instruments ([#51](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/51)) ([70f0ef5](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/70f0ef58d3224d412ffc13838407e49c9fcba5ea))
* **rust:** Keep recording behind the generated typed instruments ([#50](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/50)) ([b1acbb4](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/b1acbb40bc063fc8113084b953e14612c5f62dd2))

## [0.1.4](https://github.com/TrogonStack/trogonstack-weaver-packages/compare/v0.1.3...v0.1.4) (2026-10-13)


### Bug Fixes

* **go:** Drop invalid enum values instead of recording empty attributes ([#47](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/47)) ([47bbcf2](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/47bbcf2b025275a9df0f2743a541a83a947b238f))

## [0.1.3](https://github.com/TrogonStack/trogonstack-weaver-packages/compare/v0.1.2...v0.1.3) (2026-10-13)


### Features

* **rust:** Accept the global meter provider without a wrapper type ([#45](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/45)) ([45342bf](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/45342bfe0fd6c23b11034bb12b4ce33bf38d79e8))


### Bug Fixes

* **go:** Align generated names with the official semantic conventions packages ([#44](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/44)) ([7942249](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/7942249efdecb1f2796b351d47462792cc4642ca))

## [0.1.2](https://github.com/TrogonStack/trogonstack-weaver-packages/compare/v0.1.1...v0.1.2) (2026-10-13)


### Bug Fixes

* **rust:** Mirror the official semantic conventions crate layout ([#42](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/42)) ([6ae509a](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/6ae509a4d0b5e5145694d3c0ca9afd5233bdbfc1))

## [0.1.1](https://github.com/TrogonStack/trogonstack-weaver-packages/compare/v0.1.0...v0.1.1) (2026-10-05)


### Features

* Keep Rust telemetry aligned with registry conventions ([#40](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/40)) ([aa15622](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/aa15622facb39e52cf439beda06b6e58b78bf6d4))

## 0.1.0 (2026-10-01)


### Features

* Add go codegen template package ([#6](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/6)) ([9202a6b](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/9202a6bcf88993a3ef0933047a2acf919dceb209))
* Add go_codegen policy package ([#5](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/5)) ([25e29cf](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/25e29cf0dedf8333e2ce2d193aa7c498aaff38c7))
* **go:** Allow registries to describe their root package ([#10](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/10)) ([2cbb7fb](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/2cbb7fb3947d5087e8168fada14c8f80208bf7eb))
* **go:** Default histogram boundaries by unit ([#34](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/34)) ([e337004](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/e337004faea16b27985dce3658749f94373e8eb8))
* **go:** Document requirement levels on the generated options ([#20](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/20)) ([a0c2502](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/a0c2502fe375ec1111b28cd6ea728d6424976f8c))
* **go:** Generate a logger that carries the schema URL ([#28](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/28)) ([f217f15](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/f217f15991cf2009446473b2e832f894bc0fbc8e))
* **go:** Generate a tracer that carries the schema URL ([#27](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/27)) ([dc351ab](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/dc351ab297e847b45663cb2626137a76e152c590))
* **go:** Generate an instrument for each metric refinement ([#21](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/21)) ([170ed7c](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/170ed7c124b3cdc4b23e73594100641b5ab53c30))
* **go:** Generate events that have no namespace ([#33](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/33)) ([accb05f](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/accb05fefbeaf60314c6ea7c58bb6a3845628c8e))
* **go:** Generate observable forms of counters and gauges ([#22](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/22)) ([c13f78d](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/c13f78d015f00eb6bc8c8b26399eb5bc08b88763))
* **go:** Generate typed entities ([#38](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/38)) ([f44dfce](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/f44dfce2b0662f07b210a9536ee5e47a9e14c2da))
* **go:** Generate typed log events ([#31](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/31)) ([36f5052](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/36f5052e3cffb01190bd32366645a13262dac444))
* **go:** Generate typed span starters ([#30](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/30)) ([7e00cc7](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/7e00cc7a0fece05e3b050b1a6ca5f5a724b217f6))
* **go:** Let histograms declare their bucket boundaries ([#15](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/15)) ([1e42467](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/1e42467fc24f547ac822df2933dc7a12c179ffd4))
* **go:** Move the meter into its own package ([#26](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/26)) ([1ac7644](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/1ac76447d1b975aa464a01ddcdaa21e7de197046))
* **go:** Name the root package after its import path ([#25](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/25)) ([4087917](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/408791767ba00673e6cf593502de744470f349c6))
* **go:** Read the value type from the upstream code generation annotation ([#18](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/18)) ([84f72a3](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/84f72a3780d5d83a314c6b6de7334508cb11bda3))
* **go:** Require a versioned schema URL ([#16](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/16)) ([fb133f4](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/fb133f460f6892c47ba8f91b405d4338ed5298a0))
* **go:** Tie generated instruments to the registry schema URL ([#12](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/12)) ([342fa99](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/342fa99f0d3bc10923da777e3666e7f7ad4c106f))
* **go:** Type attributes imported from generated dependencies ([#35](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/35)) ([15db8a2](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/15db8a2344efcd8f6190495c8884c0c6ccc13dc5))


### Bug Fixes

* **go:** Fail generation when filtering drops a required attribute ([#14](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/14)) ([39ecfce](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/39ecfcece2272a7188bf6494f68e371c42370b41))
* **go:** Render every enum member type the registry allows ([#19](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/19)) ([350accc](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/350acccb6029268cc93bdd488cc3d80c309232bc))
* **go:** Support metrics that reference imported attributes ([#11](https://github.com/TrogonStack/trogonstack-weaver-packages/issues/11)) ([043e750](https://github.com/TrogonStack/trogonstack-weaver-packages/commit/043e75055019c8f3c128e619dbff66da48c8fce9))
