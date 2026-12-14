<div align="center">

# عملية الإصدار - MacXVM

[![الإصدار](https://img.shields.io/badge/version-1.2.5-2563eb?style=flat-square&logo=semver)](../CHANGELOG.md)
[![الرخصة](https://img.shields.io/badge/license-Apache--2.0-dc2626?style=flat-square)](../LICENSE)
![Rust](https://img.shields.io/badge/rust-1.85%2B-16a34a?style=flat-square&logo=rust)
![المنصة](https://img.shields.io/badge/platform-Linux-9333ea?style=flat-square&logo=linux)

</div>

---

## اللغة

<a href="RELEASE.md">🇬🇧 English</a> · <a href="RELEASE_AR.md">🇸🇦 العربية</a>

---

تقرير قبول العتاد هو بوابة العتاد. يجوز نشر إصدارات البرمجيات من harness
المرحلة 6 قبل وجود ذلك التقرير؛ ويُشترط التقرير قبل ادعاء حالة الدعم العتادي على
host NVIDIA المرجعي.

## البوابة

1. نجاح `macxvm doctor` و`macxvm backend verify`.
2. تثبيت macOS 26.4+ وإقلاعه وإعادة تشغيله.
3. نجاح `macxvm accept mac --perf-seconds 10`؛ `>= 55 fps`، `<= 50 ms`،
   ومثلث Metal، وXcode/simulator، وكتابة/قراءة WebDAV.
4. فحوص لقطة شاشة Metal HUD وصوت Safari والفحوص البصرية يدوية.
5. Wayland GNOME وKDE وX11؛ إعادة تشغيل host؛ soak لمدة أربع ساعات.

أي بند فاشل يمنع وسم hardware-supported. يُرفق التقرير بالإصدار عند توفره.

## التحضير

```sh
# set Cargo.toml [workspace.package].version and README/CHANGELOG to the release
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
sha256sum -c patches/SHA256SUMS
cargo run -q -p macxvm-cli -- backend build --dry-run
cargo run -q -p macxvm-xtask -- source
cargo run -q -p macxvm-xtask -- package --format all
```

أرشيف المصدر هو `target/package/macxvm-<version>-source.tar.gz`، ويُبنى بواسطة
`git archive` من commit الإصدار. تحتوي الحزم على الملفات التنفيذية الأربعة
وdesktop entry والأيقونة والتراخيص ووثائق native؛ ولا يُضمَّن backend الخاص
بـGPU. تعريفات COPR وPPA في `.packit.yaml` و`debian/`؛ وخطواتها في
[PACKAGING.md](PACKAGING.md).

## manifest التحديث

يستخدم manifest الموقّع `macxvm-update-v1` ويوقّع
`version + "\n" + url + "\n" + sha256` بخوارزمية Ed25519. انشر المفتاح العام
منفصلًا. يرفض `macxvm update apply` العمل عند وجود VM أو daemon قيد التشغيل،
ويستبدل الملف التنفيذي فقط مع الحفاظ على قرص VM.

## QEMU والتراخيص

الإصدار الذي يوزّع ملفًا تنفيذيًا لـbackend يجب أن يوزّع أيضًا المصدر المقابل
ونصوص GPL/LGPL. لا يضمّن هذا الإصدار backend: إذ يبني setup كلاً من reims-vgpu
وQEMU وmetal2vulkan من الإصدارات المثبّتة في `third_party/revisions.toml`
والرقع في `patches/`، التي تُقفل قيم SHA-256 الخاصة بها وتُسجَّل في manifest
الخاص بـbackend. توضّح `NOTICE` و`THIRD_PARTY_NOTICES.md` و
`macxvm backend notices` الالتزامات.

## النشر

```sh
git tag -a v<version> -m "MacXVM <version>"
git push origin v<version>
```

يتحقق سير عمل الإصدار من تطابق tag مع إصدار workspace، ويبني RPM/DEB وأرشيف
المصدر، ويكتب `SHA256SUMS`، ويرفعها مع قسم سجل التغييرات كملاحظات. لا تدفع إن
لم تُجتز البوابة.

## الحالي

إصدار workspace هو `1.2.5` و`v1.2.5` هو إصدار البرمجيات الحالي. يظل تقرير
قبول العتاد على host NVIDIA المرجعي هو البوابة لادعاء دعم العتاد، لا لنشر
مخرجات البرمجيات.
