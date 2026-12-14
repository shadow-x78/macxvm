<div align="center">

# دليل التغليف - MacXVM

[![الإصدار](https://img.shields.io/badge/version-1.2.5-2563eb?style=flat-square&logo=semver)](../CHANGELOG.md)
[![الرخصة](https://img.shields.io/badge/license-Apache--2.0-dc2626?style=flat-square)](../LICENSE)
![Rust](https://img.shields.io/badge/rust-1.85%2B-16a34a?style=flat-square&logo=rust)
![المنصة](https://img.shields.io/badge/platform-Linux-9333ea?style=flat-square&logo=linux)

</div>

---

## المحتويات

- [مزامنة الإصدار](#مزامنة-الإصدار)
- [مصفوفة الحزم](#مصفوفة-الحزم)
- [الحزم المحلية](#الحزم-المحلية)
- [أرشيفات المصدر](#أرشيفات-المصدر)
- [Fedora / RHEL / openSUSE (COPR)](#fedora--rhel--opensuse-copr)
- [Debian / Ubuntu / Linux Mint (.deb)](#debian--ubuntu--linux-mint-deb)
- [إصدارات GitHub](#إصدارات-github)
- [التوقيع والبصمات](#التوقيع-والبصمات)
- [الرخصة](#الرخصة)

---

## مزامنة الإصدار

إصدار مساحة العمل في `Cargo.toml` هو المصدر الوحيد للحقيقة. يجب تحديث كل
المستهلكين قبل وسم الإصدار:

- `Cargo.toml` - `[workspace.package].version`
- `data/macxvm-copr.spec` - `%global version`
- `debian/changelog` - المدخل الأول
- شارات `README.md` و`README_AR.md` وملفات `docs/*.md`
- `CHANGELOG.md` - قسم `## [X.Y.Z]`

يتحقق `scripts/check-versions.sh` من المواضع أعلاه ويعمل داخل CI.

## مصفوفة الحزم

| القناة | الصيغة | الإعداد | الحالة |
| --- | --- | --- | --- |
| إصدارات GitHub | RPM وDEB وأرشيف مصدر | `.github/workflows/release.yml` | منشور للإصدار `v1.2.5` |
| Fedora / RHEL / openSUSE | RPM عبر COPR | `data/macxvm-copr.spec`، `.packit.yaml` | جاهز؛ أرسل مشروع COPR |
| Debian / Ubuntu / Mint | DEB عبر PPA | `debian/` | جاهز؛ ارفع بعد المراجعة |
| Linux محليا | RPM وDEB | `macxvm-xtask package` | يعمل |
| أي Linux | أرشيف مصدر | `macxvm-xtask source` | يعمل |

لا يُضمَّن backend الخاص بـ GPU. يبني `macxvm backend build` مصادر
reims-vgpu وQEMU وmetal2vulkan المثبّتة لكل مستخدم، فتبقى الحزم صغيرة
ويتبع backend تحديثات تعريف NVIDIA.

## الحزم المحلية

ابنِ برامج الإصدار والصيغتين:

```bash
cargo build --release --workspace
cargo run -q -p macxvm-xtask -- package --format all
```

الخرج في `target/package/`:

```text
macxvm-1.2.5-1.x86_64.rpm
macxvm_1.2.5_amd64.deb
```

لبناء صيغة واحدة استخدم `--format rpm` أو `--format deb`.

## أرشيفات المصدر

أرشيف الإصدار هو `git archive` للالتزام الموسوم:

```bash
cargo run -q -p macxvm-xtask -- source
```

ينتج إجراء Packit ملفين لـ COPR:

```bash
bash scripts/packit-archive.sh
```

- `macxvm-1.2.5.tar.gz` - شجرة المصدر
- `macxvm-vendor-1.2.5.tar.zst` - حزم Rust المستنسخة

يُستبعد الأرشيفان من شجرة المصدر ويوضعان في `data/` لبناء COPR.

## Fedora / RHEL / openSUSE (COPR)

يبني COPR من المصدر ويحتاج حزم Rust المستنسخة:

1. ارفع المستودع إلى GitHub.
2. أنشئ مشروع COPR باسم `shadow-x78/macxvm`.
3. اربط المستودع بـ Packit وشغّل `packit build in copr`.
4. بعد نشر المشروع ثبّت:

```bash
sudo dnf copr enable shadow-x78/macxvm -y
sudo dnf install macxvm -y
```

مواصفة RPM في `data/macxvm-copr.spec`، ويوفر `packit-archive.sh`
المصدرين `Source0` و`Source1`. تتطلب الحزمة `gtk4` و`vulkan-loader`
و`openssh-clients` و`tar`. يبني المستخدم backend بعد التثبيت.

يشغّل Packit بناء COPR من طلبات السحب. أول تشغيل ناجح ينشئ
`shadow-x78/macxvm`، والتشغيلات التالية تحدّث المشروع نفسه.

## Debian / Ubuntu / Linux Mint (.deb)

حزمة المصدر Debian في `debian/` وتستخدم debhelper. ابنها بـ:

```bash
scripts/package-deb.sh
```

يبني السكربت برامج الإصدار، يضعها في `prebuilt/`، ثم يشغّل
`dpkg-buildpackage -b -uc -us`. تخرج الحزمة `.deb` في المجلد الأب. احذف
`prebuilt/` بعد ذلك لإبقاء الشجرة نظيفة.

لرفع المصدر فقط إلى PPA:

```bash
dpkg-buildpackage -S -uc -us
dput ppa:shadow-x78/ppa ../macxvm_1.2.5-1_source.changes
```

يستخدم بناء PPA برامج `prebuilt/` عند وجودها، فلا يحتاج Launchpad إلى
إصدار Rust أحدث. البناء النظيف من المصدر يحتاج Rust 1.85 أو أحدث ورؤوس
تطوير GTK4.

## إصدارات GitHub

يبني سير عمل الإصدار RPM وDEB وأرشيف المصدر، ويكتب ملف SHA-256 لكل أصل،
وينشرها في الإصدار الموسوم. يجب أن يكون الوسم موقّعًا ومطابقًا لـ
`Cargo.toml`.

## التوقيع والبصمات

لكل أصل إصدار ملف `.sha256` مرافق. تحقّق من التنزيل بـ:

```bash
sha256sum -c macxvm_1.2.5_amd64.deb.sha256
```

يعمل سير الإصدار فقط بعد نجاح مهمة القبول العتادي.

## الرخصة

MacXVM مرخّص بـ Apache-2.0. تثبّت الحزمة `LICENSE` و`NOTICE` و
`THIRD_PARTY_NOTICES.md` ضمن مجلد الوثائق.
