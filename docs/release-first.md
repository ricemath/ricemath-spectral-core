# The first release: steps of the owner

The workflows publish only for a tag. A manual start of a workflow is a dry run. No workflow keeps a
stored secret. The versions in this page are the versions of the files today: change them to the
version that you release. The tag must equal the version, or the workflow stops.

## 1. crates.io (tag `v0.1.0`)

1. `publish = false` is already removed from `Cargo.toml`.
2. On crates.io, publish the first version by hand once: `cargo publish --locked`. Trusted publishing
   needs a crate that exists.
3. In the settings of the crate, add a trusted publisher: repository `ricemath/ricemath-spectral-core`,
   workflow `release.yml`, environment `crates-io`.
4. Create the GitHub environment `crates-io`.
5. Push the tag `v0.1.0`. The `check` job runs, then `publish-crate`. It skips a version that exists.
6. Check: open `https://crates.io/crates/ricemath-spectral-core` and see the version. Run
   `cargo add ricemath-spectral-core` in a new project and build it.

## 2. npm (tag `npm-v0.1.0`)

1. Create the GitHub environment `npm`.
2. On npmjs.com, add a trusted publisher for `@ricemath/spectral-core`: workflow `npm.yml`,
   environment `npm`. (Publish a first version by hand when npm needs the package to exist.)
3. Start the workflow by hand and read the dry run.
4. Push the tag `npm-v0.1.0`. The version of `wasm/js/package.json` must be `0.1.0`.
5. Check: `npm view @ricemath/spectral-core version`. Run `npm install @ricemath/spectral-core` in a
   new folder and call `init()`.

## 3. CPAN (tag `perl-v0.1.0`)

PAUSE has no OpenID Connect login, so the workflow stores no PAUSE password and does not upload.

1. Push the tag `perl-v0.1.0`. The workflow builds the distribution, tests it and checks the tag.
2. Download the artifact `perl-dist`.
3. Upload the tarball `Math-RiceMath-SpectralCore-0.1.0.tar.gz` at pause.perl.org with your own login.
4. Check: `https://metacpan.org/release/Math-RiceMath-SpectralCore`. Run
   `cpanm Math::RiceMath::SpectralCore` in a clean place.

## 4. Go (tag `go/v0.1.0`)

The module path is `ricemath.com/spectral-core`. The module lives in the folder `go/`.

1. Serve the path `ricemath.com/spectral-core` with a `go-import` meta tag that points to the
   repository and the folder `go/`. Do this on the server of ricemath.com.
2. Push the tag `go/v0.1.0` (a tag for a module in a sub-folder starts with the folder name).
3. Check: `https://pkg.go.dev/ricemath.com/spectral-core@v0.1.0` shows the licence and the page.
   Run `go get ricemath.com/spectral-core@v0.1.0` in a new module.
