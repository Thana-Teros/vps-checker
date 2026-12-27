# Inventaire des licences des dépendances Rust

Inventaire de Cargo.lock obtenu avec `cargo metadata --locked --format-version 1 --all-features` pour toutes les plateformes. Les expressions ci-dessous sont celles déclarées par chaque composant. OR indique un choix de licences, AND indique plusieurs obligations. Les dépendances restent sous leurs propres licences.

Les fichiers de licence et notices livrés dans les archives des crates sont rassemblés dans THIRD-PARTY-NOTICES.txt, y compris pour les dépendances de build et les plateformes non utilisées dans les images Linux. Les métadonnées et textes sont ceux des versions épinglées.

`r-efi` 7.2.0 ne contient pas de fichier LICENSE dans son archive publiée. Son README et son fichier AUTHORS exposent sa licence triple et sont inclus dans les notices. Ce composant est destiné aux cibles UEFI et ne correspond pas aux binaires Docker Linux.

Les certificats fournis par webpki-roots relèvent de CDLA-Permissive-2.0. Leur licence reste distincte de celle du projet et figure dans les notices. Les expressions MIT, Apache-2.0, ISC et BSD sont des licences permissives. La combinaison Apache-2.0 avec la GPL version 3 est reconnue par GNU. Unicode-3.0 et CDLA-Permissive-2.0 imposent la conservation de leurs textes et notices. Les expressions contenant OR laissent le choix entre les licences indiquées. La présence d'une option LGPL-2.1-or-later dans une telle expression ne modifie pas les autres options.

## Image système Debian distroless

Inventaire extrait des métadonnées Debian des images 0.3.0 amd64 et arm64. Les deux contiennent les mêmes versions ci-dessous. L'image de base est épinglée dans le Dockerfile à `sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f`. Les notices copyright originales présentes dans l'image sont conservées en fin de `THIRD-PARTY-NOTICES.txt`. Elles détaillent les licences par fichier, qui peuvent être multiples au sein d'un paquet. Les paquets GCC utilisent les mentions du paquet `gcc-12-base`.

| Paquet | Version | Notice Debian dans l'image |
| --- | --- | --- |
| base-files | 12.4+deb12u15 | `/usr/share/doc/base-files/copyright` |
| ca-certificates | 20250419~deb12u1 | `/usr/share/doc/ca-certificates/copyright` |
| gcc-12-base | 12.2.0-14+deb12u1 | `/usr/share/doc/gcc-12-base/copyright` |
| libc6 | 2.36-9+deb12u14 | `/usr/share/doc/libc6/copyright` |
| libgcc-s1 | 12.2.0-14+deb12u1 | `/usr/share/doc/gcc-12-base/copyright` |
| libgomp1 | 12.2.0-14+deb12u1 | `/usr/share/doc/gcc-12-base/copyright` |
| libssl3 | 3.0.20-1~deb12u2 | `/usr/share/doc/libssl3/copyright` |
| libstdc++6 | 12.2.0-14+deb12u1 | `/usr/share/doc/gcc-12-base/copyright` |
| media-types | 10.0.0 | `/usr/share/doc/media-types/copyright` |
| netbase | 6.4 | `/usr/share/doc/netbase/copyright` |
| tzdata | 2026b-0+deb12u1 | `/usr/share/doc/tzdata/copyright` |

Les composants Debian et leurs sources restent disponibles via [Debian Sources](https://sources.debian.org/) et les images de base via [Google Distroless](https://github.com/GoogleContainerTools/distroless). La licence de l'application ne remplace pas les licences des paquets système.

## Outils des workflows GitHub Actions

Les fichiers de licence aux références utilisées par les workflows ont été consultés. Ces actions s'exécutent dans la CI et gardent leurs licences respectives.

| Action | Référence | Licence | Texte |
| --- | --- | --- | --- |
| actions/checkout | v4 | MIT | [LICENSE](https://github.com/actions/checkout/blob/v4/LICENSE) |
| actions/upload-artifact | v4 | MIT | [LICENSE](https://github.com/actions/upload-artifact/blob/v4/LICENSE) |
| actions/download-artifact | v4 | MIT | [LICENSE](https://github.com/actions/download-artifact/blob/v4/LICENSE) |
| dtolnay/rust-toolchain | stable | MIT | [LICENSE](https://github.com/dtolnay/rust-toolchain/blob/stable/LICENSE) |
| docker/setup-qemu-action | v3 | Apache-2.0 | [LICENSE](https://github.com/docker/setup-qemu-action/blob/v3/LICENSE) |
| docker/setup-buildx-action | v3 | Apache-2.0 | [LICENSE](https://github.com/docker/setup-buildx-action/blob/v3/LICENSE) |
| docker/login-action | v3 | Apache-2.0 | [LICENSE](https://github.com/docker/login-action/blob/v3/LICENSE) |

Les images de compilation et outils installés dans la CI ont leurs propres dépendances. Le présent inventaire de la CI se limite aux actions directement référencées par les workflows.

## Dépendances Cargo

| Composant | Version | Licence déclarée | Source |
| --- | --- | --- | --- |
| atomic-waker | 1.1.2 | `Apache-2.0 OR MIT` | [crates.io](https://crates.io/crates/atomic-waker/1.1.2) |
| base64 | 0.22.1 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/base64/0.22.1) |
| base64 | 0.23.1 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/base64/0.23.1) |
| bitflags | 2.13.2 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/bitflags/2.13.2) |
| bumpalo | 3.20.4 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/bumpalo/3.20.4) |
| bytes | 1.12.2 | `MIT` | [crates.io](https://crates.io/crates/bytes/1.12.2) |
| cc | 1.16.0 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/cc/1.16.0) |
| cfg_aliases | 0.2.2 | `MIT` | [crates.io](https://crates.io/crates/cfg_aliases/0.2.2) |
| cfg-if | 1.0.5 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/cfg-if/1.0.5) |
| chacha20 | 0.10.2 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/chacha20/0.10.2) |
| cpufeatures | 0.3.2 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/cpufeatures/0.3.2) |
| deranged | 0.5.9 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/deranged/0.5.9) |
| displaydoc | 0.2.7 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/displaydoc/0.2.7) |
| dotenvy | 0.15.7 | `MIT` | [crates.io](https://crates.io/crates/dotenvy/0.15.7) |
| errno | 0.3.15 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/errno/0.3.15) |
| find-msvc-tools | 0.1.18 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/find-msvc-tools/0.1.18) |
| form_urlencoded | 1.2.3 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/form_urlencoded/1.2.3) |
| futures-channel | 0.3.34 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/futures-channel/0.3.34) |
| futures-core | 0.3.34 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/futures-core/0.3.34) |
| futures-task | 0.3.34 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/futures-task/0.3.34) |
| futures-util | 0.3.34 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/futures-util/0.3.34) |
| getrandom | 0.2.17 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/getrandom/0.2.17) |
| getrandom | 0.4.4 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/getrandom/0.4.4) |
| http | 1.6.0 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/http/1.6.0) |
| http-body | 1.1.0 | `MIT` | [crates.io](https://crates.io/crates/http-body/1.1.0) |
| http-body-util | 0.1.5 | `MIT` | [crates.io](https://crates.io/crates/http-body-util/0.1.5) |
| httparse | 1.10.1 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/httparse/1.10.1) |
| hyper | 1.13.1 | `MIT` | [crates.io](https://crates.io/crates/hyper/1.13.1) |
| hyper-rustls | 0.27.11 | `Apache-2.0 OR ISC OR MIT` | [crates.io](https://crates.io/crates/hyper-rustls/0.27.11) |
| hyper-util | 0.1.22 | `MIT` | [crates.io](https://crates.io/crates/hyper-util/0.1.22) |
| icu_collections | 2.4.0 | `Unicode-3.0` | [crates.io](https://crates.io/crates/icu_collections/2.4.0) |
| icu_locale_core | 2.4.0 | `Unicode-3.0` | [crates.io](https://crates.io/crates/icu_locale_core/2.4.0) |
| icu_normalizer | 2.4.0 | `Unicode-3.0` | [crates.io](https://crates.io/crates/icu_normalizer/2.4.0) |
| icu_normalizer_data | 2.4.0 | `Unicode-3.0` | [crates.io](https://crates.io/crates/icu_normalizer_data/2.4.0) |
| icu_properties | 2.4.0 | `Unicode-3.0` | [crates.io](https://crates.io/crates/icu_properties/2.4.0) |
| icu_properties_data | 2.4.0 | `Unicode-3.0` | [crates.io](https://crates.io/crates/icu_properties_data/2.4.0) |
| icu_provider | 2.4.0 | `Unicode-3.0` | [crates.io](https://crates.io/crates/icu_provider/2.4.0) |
| idna | 1.1.0 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/idna/1.1.0) |
| idna_adapter | 1.2.2 | `Apache-2.0 OR MIT` | [crates.io](https://crates.io/crates/idna_adapter/1.2.2) |
| ipnet | 2.12.3 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/ipnet/2.12.3) |
| itoa | 1.0.19 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/itoa/1.0.19) |
| js-sys | 0.3.108 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/js-sys/0.3.108) |
| libc | 0.2.192 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/libc/0.2.192) |
| litemap | 0.8.3 | `Unicode-3.0` | [crates.io](https://crates.io/crates/litemap/0.8.3) |
| log | 0.4.35 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/log/0.4.35) |
| lru-slab | 0.1.3 | `MIT OR Apache-2.0 OR Zlib` | [crates.io](https://crates.io/crates/lru-slab/0.1.3) |
| memchr | 2.8.4 | `Unlicense OR MIT` | [crates.io](https://crates.io/crates/memchr/2.8.4) |
| mio | 1.2.6 | `MIT` | [crates.io](https://crates.io/crates/mio/1.2.6) |
| num-conv | 0.2.2 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/num-conv/0.2.2) |
| once_cell | 1.21.4 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/once_cell/1.21.4) |
| percent-encoding | 2.3.2 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/percent-encoding/2.3.2) |
| pin-project-lite | 0.2.19 | `Apache-2.0 OR MIT` | [crates.io](https://crates.io/crates/pin-project-lite/0.2.19) |
| potential_utf | 0.1.6 | `Unicode-3.0` | [crates.io](https://crates.io/crates/potential_utf/0.1.6) |
| powerfmt | 0.2.1 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/powerfmt/0.2.1) |
| proc-macro2 | 1.0.112 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/proc-macro2/1.0.112) |
| quinn | 0.11.12 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/quinn/0.11.12) |
| quinn-proto | 0.11.19 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/quinn-proto/0.11.19) |
| quinn-udp | 0.5.16 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/quinn-udp/0.5.16) |
| quote | 1.0.47 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/quote/1.0.47) |
| r-efi | 7.2.0 | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | [crates.io](https://crates.io/crates/r-efi/7.2.0) |
| rand | 0.10.5 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/rand/0.10.5) |
| rand_core | 0.10.1 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/rand_core/0.10.1) |
| rand_pcg | 0.10.3 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/rand_pcg/0.10.3) |
| reqwest | 0.12.28 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/reqwest/0.12.28) |
| ring | 0.17.14 | `Apache-2.0 AND ISC` | [crates.io](https://crates.io/crates/ring/0.17.14) |
| rustc-hash | 2.1.5 | `Apache-2.0 OR MIT` | [crates.io](https://crates.io/crates/rustc-hash/2.1.5) |
| rustls | 0.23.49 | `Apache-2.0 OR ISC OR MIT` | [crates.io](https://crates.io/crates/rustls/0.23.49) |
| rustls-pki-types | 1.16.0 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/rustls-pki-types/1.16.0) |
| rustls-webpki | 0.103.17 | `ISC` | [crates.io](https://crates.io/crates/rustls-webpki/0.103.17) |
| rustversion | 1.0.23 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/rustversion/1.0.23) |
| ryu | 1.0.23 | `Apache-2.0 OR BSL-1.0` | [crates.io](https://crates.io/crates/ryu/1.0.23) |
| serde | 1.0.230 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/serde/1.0.230) |
| serde_core | 1.0.230 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/serde_core/1.0.230) |
| serde_derive | 1.0.230 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/serde_derive/1.0.230) |
| serde_json | 1.0.157 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/serde_json/1.0.157) |
| serde_urlencoded | 0.7.1 | `MIT/Apache-2.0` | [crates.io](https://crates.io/crates/serde_urlencoded/0.7.1) |
| shlex | 2.0.1 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/shlex/2.0.1) |
| signal-hook-registry | 1.4.9 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/signal-hook-registry/1.4.9) |
| slab | 0.4.12 | `MIT` | [crates.io](https://crates.io/crates/slab/0.4.12) |
| smallvec | 1.16.7 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/smallvec/1.16.7) |
| socket2 | 0.6.7 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/socket2/0.6.7) |
| stable_deref_trait | 1.2.1 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/stable_deref_trait/1.2.1) |
| subtle | 2.6.1 | `BSD-3-Clause` | [crates.io](https://crates.io/crates/subtle/2.6.1) |
| syn | 3.0.10 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/syn/3.0.10) |
| sync_wrapper | 1.0.3 | `Apache-2.0` | [crates.io](https://crates.io/crates/sync_wrapper/1.0.3) |
| synstructure | 0.14.0 | `MIT` | [crates.io](https://crates.io/crates/synstructure/0.14.0) |
| thiserror | 2.0.24 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/thiserror/2.0.24) |
| thiserror-impl | 2.0.24 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/thiserror-impl/2.0.24) |
| time | 0.3.55 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/time/0.3.55) |
| time-core | 0.1.9 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/time-core/0.1.9) |
| time-macros | 0.2.32 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/time-macros/0.2.32) |
| tinystr | 0.8.5 | `Unicode-3.0` | [crates.io](https://crates.io/crates/tinystr/0.8.5) |
| tinyvec | 1.13.3 | `Zlib OR Apache-2.0 OR MIT` | [crates.io](https://crates.io/crates/tinyvec/1.13.3) |
| tokio | 1.55.0 | `MIT` | [crates.io](https://crates.io/crates/tokio/1.55.0) |
| tokio-macros | 2.7.2 | `MIT` | [crates.io](https://crates.io/crates/tokio-macros/2.7.2) |
| tokio-rustls | 0.26.6 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/tokio-rustls/0.26.6) |
| tower | 0.5.3 | `MIT` | [crates.io](https://crates.io/crates/tower/0.5.3) |
| tower-http | 0.6.11 | `MIT` | [crates.io](https://crates.io/crates/tower-http/0.6.11) |
| tower-layer | 0.3.3 | `MIT` | [crates.io](https://crates.io/crates/tower-layer/0.3.3) |
| tower-service | 0.3.3 | `MIT` | [crates.io](https://crates.io/crates/tower-service/0.3.3) |
| tracing | 0.1.45 | `MIT` | [crates.io](https://crates.io/crates/tracing/0.1.45) |
| tracing-core | 0.1.37 | `MIT` | [crates.io](https://crates.io/crates/tracing-core/0.1.37) |
| try-lock | 0.2.5 | `MIT` | [crates.io](https://crates.io/crates/try-lock/0.2.5) |
| unicode-ident | 1.0.27 | `(MIT OR Apache-2.0) AND Unicode-3.0` | [crates.io](https://crates.io/crates/unicode-ident/1.0.27) |
| untrusted | 0.9.0 | `ISC` | [crates.io](https://crates.io/crates/untrusted/0.9.0) |
| url | 2.5.9 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/url/2.5.9) |
| utf_types | 1.0.0 | `Apache-2.0 OR MIT` | [crates.io](https://crates.io/crates/utf_types/1.0.0) |
| utf8_iter | 1.1.0 | `Apache-2.0 OR MIT` | [crates.io](https://crates.io/crates/utf8_iter/1.1.0) |
| want | 0.3.2 | `MIT` | [crates.io](https://crates.io/crates/want/0.3.2) |
| wasi | 0.11.1+wasi-snapshot-preview1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | [crates.io](https://crates.io/crates/wasi/0.11.1+wasi-snapshot-preview1) |
| wasm-bindgen | 0.2.131 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/wasm-bindgen/0.2.131) |
| wasm-bindgen-futures | 0.4.81 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/wasm-bindgen-futures/0.4.81) |
| wasm-bindgen-macro | 0.2.131 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/wasm-bindgen-macro/0.2.131) |
| wasm-bindgen-macro-support | 0.2.131 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/wasm-bindgen-macro-support/0.2.131) |
| wasm-bindgen-shared | 0.2.131 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/wasm-bindgen-shared/0.2.131) |
| web-sys | 0.3.108 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/web-sys/0.3.108) |
| web-time | 1.1.0 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/web-time/1.1.0) |
| webpki-roots | 1.0.12 | `CDLA-Permissive-2.0` | [crates.io](https://crates.io/crates/webpki-roots/1.0.12) |
| windows_aarch64_gnullvm | 0.52.6 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/windows_aarch64_gnullvm/0.52.6) |
| windows_aarch64_msvc | 0.52.6 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/windows_aarch64_msvc/0.52.6) |
| windows_i686_gnu | 0.52.6 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/windows_i686_gnu/0.52.6) |
| windows_i686_gnullvm | 0.52.6 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/windows_i686_gnullvm/0.52.6) |
| windows_i686_msvc | 0.52.6 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/windows_i686_msvc/0.52.6) |
| windows_x86_64_gnu | 0.52.6 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/windows_x86_64_gnu/0.52.6) |
| windows_x86_64_gnullvm | 0.52.6 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/windows_x86_64_gnullvm/0.52.6) |
| windows_x86_64_msvc | 0.52.6 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/windows_x86_64_msvc/0.52.6) |
| windows-link | 0.101.0 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/windows-link/0.101.0) |
| windows-link | 0.2.1 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/windows-link/0.2.1) |
| windows-sys | 0.52.0 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/windows-sys/0.52.0) |
| windows-sys | 0.61.2 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/windows-sys/0.61.2) |
| windows-targets | 0.52.6 | `MIT OR Apache-2.0` | [crates.io](https://crates.io/crates/windows-targets/0.52.6) |
| writeable | 0.6.4 | `Unicode-3.0` | [crates.io](https://crates.io/crates/writeable/0.6.4) |
| yoke | 0.8.4 | `Unicode-3.0` | [crates.io](https://crates.io/crates/yoke/0.8.4) |
| yoke-derive | 0.8.4 | `Unicode-3.0` | [crates.io](https://crates.io/crates/yoke-derive/0.8.4) |
| zerofrom | 0.1.8 | `Unicode-3.0` | [crates.io](https://crates.io/crates/zerofrom/0.1.8) |
| zerofrom-derive | 0.1.8 | `Unicode-3.0` | [crates.io](https://crates.io/crates/zerofrom-derive/0.1.8) |
| zeroize | 1.9.2 | `Apache-2.0 OR MIT` | [crates.io](https://crates.io/crates/zeroize/1.9.2) |
| zerotrie | 0.2.5 | `Unicode-3.0` | [crates.io](https://crates.io/crates/zerotrie/0.2.5) |
| zerovec | 0.11.9 | `Unicode-3.0` | [crates.io](https://crates.io/crates/zerovec/0.11.9) |
| zerovec-derive | 0.11.7 | `Unicode-3.0` | [crates.io](https://crates.io/crates/zerovec-derive/0.11.7) |
| zmij | 1.0.23 | `MIT` | [crates.io](https://crates.io/crates/zmij/1.0.23) |
