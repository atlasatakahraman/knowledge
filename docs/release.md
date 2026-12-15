# Make a release

For the maintainer. A release is eight archives (`build.yml`'s targets), one `SHA256SUMS` over
them, `attestation.jsonl`, one build attestation for all eight, and `SHA256SUMS.sig`, the
maintainer's signature. CI makes everything but the signature, which is made by hand on the
maintainer's machine, so the key never reaches GitHub. Users check all three: [verify.md](verify.md).

## The release key, once

A key of its own, with a passphrase, kept apart from the per-machine key that signs commits. That
key has no passphrase because the hooks commit with nobody present, so anything running as you
could use it; this one needs you there.

```bash
ssh-keygen -t ed25519 -C knowledge-release -f ~/.ssh/knowledge_release_ed25519
```

Back up the private half offline; it never goes to GitHub or to a second machine. The public half
is the one line of `allowed_signers` at the repo root, limited to file signatures:

```
atlasatakahraman namespaces="file" ssh-ed25519 <the .pub's key> knowledge-release
```

To replace the key, add the new line to `allowed_signers` in a release still signed by the old one,
then drop the old line in the next.

## Each release

`main` need not be pushed first: `release.yml` runs every check `build.yml` runs, on the tagged
commit and all eight targets, before it builds anything, and a failed check means no archive and no
draft. What a visitor's agent reads, `AGENTS.md`, the README and the install docs, stays on your
machine until step 9 when it describes the new release: an agent reads `main` the moment it is
pushed.

1. Measure again when the docs changed since the last release: the benchmark reads them, so a new
   page or a longer one moves the README's numbers. [benchmark.md](benchmark.md) says how. New
   numbers go there, onto the buttons (`assets/build.ts`, `assets/i18n.mjs`) and into the READMEs,
   and `checks/stage-9.sh` compares them.
2. Set `version` in `Cargo.toml`, run `cargo build` so `Cargo.lock` follows, move every other
   place `git grep` finds the old version (the plugin manifests and pins, the install docs' clone
   tag and archive names), and commit. The workflow refuses a tag that does not name this version.
3. Tag, and push the tag alone. It takes its commits along, and `main` stays where it is.
   `tag.gpgsign` signs it with the machine key.

   ```bash
   git tag v0.14.0-rc.4 -m "knowledge 0.14.0-rc.4: <one line>"
   git push origin v0.14.0-rc.4
   ```

4. `release.yml` runs the checks on all eight targets, then builds the eight archives, writes
   `SHA256SUMS`, attests the archives into `attestation.jsonl` and opens a **draft** release with
   them. Nothing is public yet.
5. Sign `SHA256SUMS`, in an empty folder. `ssh-keygen` asks for the passphrase and writes
   `SHA256SUMS.sig`:

   ```bash
   gh release download v0.14.0-rc.4 -R atlasatakahraman/knowledge -p SHA256SUMS
   ssh-keygen -Y sign -f ~/.ssh/knowledge_release_ed25519 -n file SHA256SUMS
   ```

6. Check the signature with [verify.md](verify.md) step 1 against the repo's `allowed_signers`,
   then attach it:

   ```bash
   gh release upload v0.14.0-rc.4 SHA256SUMS.sig -R atlasatakahraman/knowledge
   ```

7. Read the steps a user will get, from the draft. GitHub lists a draft among all releases only,
   never under its tag:

   ```bash
   gh api repos/atlasatakahraman/knowledge/releases --jq '.[] | select(.tag_name == "v0.14.0-rc.4")' > draft.json
   knowledge update --plan --release draft.json
   ```

   They name the archive, `SHA256SUMS`, `SHA256SUMS.sig` and `attestation.jsonl`. Download the four
   with `gh release download`, and run all of [verify.md](verify.md) on them.
8. Publish:

   ```bash
   gh release edit v0.14.0-rc.4 --draft=false -R atlasatakahraman/knowledge
   ```

9. Push `main`, now that what its docs name can be downloaded.

`workflow_dispatch` on `release.yml` is the dry run: the archives and `SHA256SUMS` are left as the
run's artifacts, with no attestation and no release.

## A test version

For trying an install on a clean machine, with a real signature and attestation, before anyone else
gets it. Its tag has a `-` (`v0.14.0-rc.1`), so `release.yml` marks the release as a pre-release:
GitHub never calls it the latest, `knowledge update` does not offer it, and the README's version
button leaves it out.

The steps are those above, up to 8, in a clone of their own: the checkout your hooks run from keeps
its version, and nothing but the tag is pushed. A clone does not take the checkout's signing settings
along, so they are copied:

```bash
from=<the checkout>
git clone "$from" ~/dev/knowledge-rc && cd ~/dev/knowledge-rc
git remote set-url origin https://github.com/atlasatakahraman/knowledge
for k in gpg.format user.signingkey commit.gpgsign tag.gpgsign; do git config $k "$(git -C "$from" config $k)"; done
```

Install it from the tag's own page, `https://github.com/atlasatakahraman/knowledge/tree/v0.14.0-rc.1`,
in place of the repository's address. A fault found there means `rc.2`, never a moved tag.
