# @product@ @version@

@product@ is a keyboard and a mouse in one, on your screen, all with one click. It writes English, French and Arabic. [The guidebook](@website@) shows every task step by step, with pictures, and [the change log](@repository@/blob/@tag@/CHANGELOG.md) says what is new.

## Windows 11

Download **@installer@** and open it. To use it without installing it, download **@portable@** instead, unpack it and open the program in it.

Your browser and Windows may warn you, because the program is new and has no paid signature. If the file came from this page, tell the browser to keep it. When Windows shows its blue warning, click the small words "More info", then "Run anyway".

Coming soon: winget. Until then, use the installer.

## Linux

For Ubuntu and Debian, download **@deb@**; [the website](@website@) tells how to install it. For most other Linux systems since 2022, with an Intel or AMD processor, the website has one command that brings **@folder@** and sets it up.

By installing or using @product@, you accept [the user agreement](@agreement@).

## Check a file

GitHub built every file here from the source at this tag. `SHA256SUMS` lists their fingerprints. To see the fingerprint of your file, type `Get-FileHash <file>` in Windows' PowerShell, or `sha256sum <file>` in a Linux terminal. The two must be the same; small or capital letters make no difference.

GitHub's own tool, `gh`, tells whether a file is really from here, once you have installed it:

```
gh attestation verify <file> --repo @repo@
```

The files that end in `sbom.cdx.json` list every part inside the packages.

Take @product@ only from here or from [the website](@website@). A copy from anywhere else is not from us.
