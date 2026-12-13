<div align="center">

<a href="https://github.com/shadow-x78/macxvm">
  <img src="https://raw.githubusercontent.com/shadow-x78/macxvm/main/assets/logo/macxvm-banner-ar.png" alt="شعار MacXVM" width="100%" />
</a>

# MacXVM

تطبيقات macOS أصلية على Linux.

[![الإصدار](https://img.shields.io/badge/version-1.1.1-007AFF?style=for-the-badge&logo=semver)](CHANGELOG.md)
[![الرخصة](https://img.shields.io/badge/license-Apache--2.0-1D1D1F?style=for-the-badge)](LICENSE)
![Rust](https://img.shields.io/badge/rust-1.85%2B-76B900?style=for-the-badge&logo=rust)
![المنصة](https://img.shields.io/badge/platform-Linux%20x86__64-5E5CE6?style=for-the-badge&logo=linux)

</div>

---

## اللغة

<a href="README.md">🇬🇧 English</a> · <a href="README_AR.md">🇸🇦 العربية</a>

---

## فهرس المحتويات

- [نظرة عامة](#نظرة-عامة)
- [المقارنة](#المقارنة)
- [حالات الاستخدام](#حالات-الاستخدام)
- [الميزات](#الميزات)
- [دعم سطح المكتب](#دعم-سطح-المكتب)
- [التثبيت](#التثبيت)
- [الاستخدام](#الاستخدام)
- [البنية المعمارية](#البنية-المعمارية)
- [هيكل المشروع](#هيكل-المشروع)
- [الأسئلة الشائعة](#الأسئلة-الشائعة)
- [التوثيق](#التوثيق)
- [المساهمة](#المساهمة)
- [الترخيص](#الرخصة)

---

<a id="overview"></a>
## نظرة عامة

يشغّل MacXVM تطبيقات macOS الفردية كنوافذ Linux أصلية. يوفّر ضيف
[reims-vgpu](https://github.com/steelbrain/reims-vgpu) المثبّت على إصدار محدّد واجهة Metal
عبر Vulkan على GPU من NVIDIA؛ ويدير daemon خاص بكل VM اتصالات QMP وVNC وSSH؛ ويعرض مضيف
نوافذ GTK4 نوافذ التطبيقات وسطح المكتب الكامل. لا يُضمَّن أي شيء من Apple: أنت توفّر
أصل مثبّت macOS وتلتزم بشروط Apple.

يتطلب Linux x86_64 مع KVM، و`/dev/udmabuf`، ونواة 7.2 أو أحدث، وGPU من NVIDIA
بدعم Vulkan 1.3، و`vm.max_map_count` بقيمة 1048576 على الأقل. يبلّغ `macxvm doctor`
عن كل جزء مفقود قبل إنشاء VM.

<a id="comparison"></a>
## المقارنة

<div dir="rtl" align="right">

| القدرة | Quickemu | OSX-KVM | UTM | **MacXVM** |
| :--- | :---: | :---: | :---: | :---: |
| مضيف Linux | ✅ | ✅ | ❌ | ✅ |
| سطح مكتب macOS كامل | ✅ | ✅ | ✅ | ✅ |
| نافذة Linux واحدة لكل تطبيق macOS | ❌ | ❌ | ❌ | ✅ |
| تطبيقات Metal عبر Vulkan على NVIDIA | ❌ | ⚠️ تمرير مباشر | ❌ | ✅ |
| حافظة ثنائية الاتجاه | ⚠️ يدوية | ⚠️ يدوية | ✅ | ✅ |
| مجلدات المضيف مشاركة داخل الضيف | ✅ 9p/virtiofs | ✅ virtiofs | ✅ | ✅ WebDAV |
| إيقاف/استئناف عند الخمول واسترداد من الأعطال | ❌ | ❌ | ⚠️ | ✅ |
| تحديث ذاتي موقّع | ❌ | ❌ | ✅ | ✅ |
| مضيف مفتوح المصدر | ✅ | ✅ | ✅ | ✅ Apache-2.0 |

</div>

تغطي المقارنة القدرات التي يستهدفها MacXVM. المشاريع الأخرى مشغّلات VM عامة
ممتازة؛ أما MacXVM فهو تكامل سطح مكتب لكل تطبيق على مضيفات NVIDIA.

<a id="use-cases"></a>
## حالات الاستخدام

- تشغيل Safari وXcode وiOS Simulator وأدوات التصميم إلى جانب تطبيقات Linux.
- بناء مشاريع macOS واختبارها على المكتب نفسه الذي يحوي سلسلة أدوات Linux.
- إبقاء macOS محصورًا في VM مع استخدام تطبيقاته كنوافذ أصلية.
- مشاركة مجلد أو الحافظة بين Linux وmacOS دون حزم RDP.
- إعادة تشغيل مثبّت macOS وسطح المكتب ومسار الاسترداد في نافذة GTK واحدة.

<a id="features"></a>
## الميزات

- نوافذ تطبيقات بلا جذر: نافذة GTK4 لكل نافذة macOS، مقصوصة من framebuffer الخاص
  بالضيف مع إعادة توجيه إدخال المؤشر ولوحة المفاتيح إليها.
- سطح مكتب كامل: نافذة واحدة لـ Setup Assistant وFinder وSystem Settings
  وRecovery.
- مكتبة تطبيقات: فحص حزم مخزّن مؤقتًا، تصنيف مدمج/مستخدم، تشغيل عبر
  bundle ID، أيقونات، اختصارات `.desktop` وتثبيت `.dmg`/`.pkg` بالنسخ.
- التكامل: حافظة ثنائية الاتجاه، مشاركات WebDAV اختيارية على loopback عند `~/MacXVM`،
  اختيار صوت PipeWire وتمرير كاميرا V4L2 مدعومة بـ USB.
- العمليات: QMP/VNC/SSH مملوكة للـ daemon، إيقاف/استئناف عند الخمول، تحديثات موقّعة،
  تشخيصات منقّحة، تقارير bench/soak واسترداد sockets القديمة.
- مسار NVIDIA: Vulkan 1.3، `/dev/udmabuf`، `vm.max_map_count` ونسخ
  reims-vgpu وQEMU وmetal2vulkan مثبّتة على إصدارات محددة مع رقع مقفلة بالتجزئة.
- العلامة التجارية: اسم العملية `MacXVM`، وأيقونة النافذة، ومدخل سطح المكتب، وسلّم
  أيقونات hicolor كامل من أصول التصميم المرفقة.
- التغليف: RPM وDEB وtarball مصدري من `git archive` مع checksums SHA-256
  لكل ملف في كل إصدار.

<a id="desktop-support"></a>
## دعم سطح المكتب

<div dir="rtl" align="right">

| البيئة | نافذة سطح المكتب | نوافذ التطبيقات | الإدخال |
|-------------|----------------|-------------|-------|
| GNOME (Wayland) | ✅ GTK4 | ✅ GTK4 | ✅ مؤشر، لوحة مفاتيح |
| KDE Plasma (Wayland) | ✅ GTK4 | ✅ GTK4 | ✅ مؤشر، لوحة مفاتيح |
| Sway / Hyprland / wlroots | ✅ GTK4 | ✅ GTK4 | ✅ مؤشر، لوحة مفاتيح |
| X11 (XFCE, MATE, LXQt, ...) | ✅ GTK4 | ✅ GTK4 | ✅ مؤشر، لوحة مفاتيح |
| أي شيء آخر مع GTK4 | ✅ | ✅ | ✅ |

</div>

تُعرض شاشة الضيف بواسطة reims-vgpu وتُبثّ عبر الـ daemon، لذا لا تعتمد على compositor
المضيف. يطبع `macxvm doctor` نوع الجلسة وGPU وإصدار Vulkan وكل متطلب أساسي مفقود.

<a id="installation"></a>
## التثبيت

**Fedora, RHEL, openSUSE (RPM):**

```bash
sudo dnf install ./macxvm-1.1.1-1.x86_64.rpm
```

**Ubuntu, Debian, Linux Mint (DEB):**

```bash
sudo apt install ./macxvm_1.1.1_amd64.deb
```

نزّل كلتا الحزمتين من [GitHub Releases](https://github.com/shadow-x78/macxvm/releases).
تثبّت الحزمة الملفات التنفيذية ومدخل سطح المكتب والأيقونات والتراخيص والمستندات
الأصلية؛ ولا يُضمَّن backend الخاص بـ GPU.

**من المصدر:**

```bash
git clone https://github.com/shadow-x78/macxvm.git ~/MacXVM
cd ~/MacXVM
cargo build --release --workspace
make install
```

ثم ابنِ الـ backend المثبّت من المصدر. يستنسخ reims-vgpu وQEMU وmetal2vulkan
عند المراجعات المقفلة، ويطبّق الرقع المقفلة بالتجزئة، وينشر backend لكل مستخدم:

```bash
macxvm doctor
macxvm backend build --yes
macxvm backend verify
```

<a id="usage"></a>
## الاستخدام

```bash
macxvm setup                              # host -> backend -> VM -> installer -> provision
macxvm create mac --macos tahoe --start   # or create and boot directly
macxvm desktop mac                        # run the macOS installer
macxvm provision mac                      # SSH key, Remote Login, sudo, JXA reporter
macxvm apps list --refresh                # scan the guest app library
macxvm apps open mac                      # rootless app windows
macxvm auto mac --open                    # wait for SSH, provision, daemon, windows
macxvm stop mac                           # graceful shutdown
```

يطبع `macxvm setup` الخطوة التالية لمضيف جديد. `macxvm auto` هو المسار بنقرة واحدة
بعد تثبيت الضيف: ينتظر SSH، ويهيّئ، ويشغّل daemon الخاص بالـ VM، ويحدّث مكتبة التطبيقات،
ويفتح النوافذ. كل أمر موثّق في [docs/COMMANDS.md](docs/COMMANDS.md).

<a id="architecture"></a>
## البنية المعمارية

```mermaid
graph TB
    subgraph host["MacXVM host (Apache-2.0)"]
        ui["GTK4 manager / desktop / app windows<br/>(macxvm-ui, macxvm-cli)"]
        daemon["macxvm-daemon<br/>(QMP · VNC · SSH · D-Bus)"]
        ui <-->|"control JSON · RGBA frames"| daemon
    end

    subgraph guest["macOS guest"]
        qemu["QEMU + reims-vgpu<br/>(pinned, built at setup)"]
    end

    daemon <-->|"QMP · VNC · SSH"| qemu
    qemu -->|"Vulkan / NVDEC"| gpu["NVIDIA GPU"]
```

الـ daemon الخاص بكل VM هو العميل الوحيد لـ QMP/VNC/SSH. يعرض socket تحكم JSON،
وsocket إطارات RGBA ثنائي، وناقل جلسة `org.macxvm.Daemon`؛ وتقرأ نوافذ GTK
الإطارات وترسل الإدخال دون فتح sockets الخاصة بـ QEMU. يبقى تعريف VM مع
`reims-ctl`؛ ويعيش الـ backend المثبّت في دليل بيانات المستخدم. التفاصيل:
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

<a id="project-structure"></a>
## هيكل المشروع

```
macxvm/
├── crates/
│   ├── macxvm-backend/      # paths, pins, manifest, patches, reims-ctl, settings
│   ├── macxvm-cli/          # commands, doctor, diagnostics, idle policy, bench
│   ├── macxvm-daemon/       # per-VM broker, control/frame protocol, D-Bus
│   ├── macxvm-guest/        # SSH, app library, clipboard, audio, installer
│   ├── macxvm-input/        # keyval/evdev/QKeyCode and pointer vocabulary
│   ├── macxvm-qmp/          # QMP client and input event builders
│   ├── macxvm-share/        # loopback WebDAV server and guest mount scripts
│   ├── macxvm-ui/           # GTK4 manager, desktop, app windows, settings
│   ├── macxvm-vnc/          # RFB client and framebuffer
│   ├── macxvm-window/       # window descriptors and geometry
│   └── macxvm-xtask/        # build, package, source and backend tasks
├── assets/
│   └── logo/                # banners, mark, app icon, social preview
├── data/                    # desktop entries, icons, RPM spec
├── debian/                  # DEB control and maintainer scripts
├── docs/                    # guides (English + Arabic)
├── patches/                 # hash-locked upstream patches
└── third_party/             # pinned revisions
```

<a id="faq"></a>
## الأسئلة الشائعة

<details>
<summary><b>هل يشحن MacXVM نظام macOS؟</b></summary>
<br>
لا. لا يشحن أي برمجيات أو firmware أو boot loader أو مثبّت أو مفاتيح من Apple. أنت
توفّر أصل المثبّت وتلتزم بشروط Apple.
</details>

<details>
<summary><b>ما وحدات GPU المدعومة؟</b></summary>
<br>
يستهدف وقت التشغيل وحدات GPU من NVIDIA بدعم Vulkan 1.3 و`/dev/udmabuf`. لا يوجد
بديل للعرض عبر CPU؛ ويبلّغ `macxvm doctor` عن أي driver مفقود أو غير مطابق
كفشل مطلوب.
</details>

<details>
<summary><b>Wayland أم X11؟</b></summary>
<br>
كلاهما. نوافذ GTK4 أصلية على Wayland وX11؛ وشاشة الضيف مبنية على framebuffer
ولا تعتمد على compositor المضيف.
</details>

<details>
<summary><b>لماذا daemon؟</b></summary>
<br>
يخدم QEMU عميل QMP واحدًا. يسلسل الـ daemon اتصالات QMP وVNC وSSH كي لا يتنازع
سطح المكتب ونوافذ التطبيقات ومشرف الخمول وأمر الإيقاف والقياسات على sockets.
</details>

<details>
<summary><b>أين مصادر الـ backend؟</b></summary>
<br>
تُستنسخ reims-vgpu وQEMU وmetal2vulkan وتُبنى من مراجعات مقفلة عند
`macxvm backend build`؛ ولا تُضمَّن في الملف التنفيذي للمضيف الخاضع لـ Apache-2.0.
يطبع `macxvm backend notices` التزامات GPL/LGPL.
</details>

<details>
<summary><b>هل يمكنني استخدام VM موجودة من AMD/VFIO؟</b></summary>
<br>
لا. تنفيذ Go/AMD-VFIO المؤرشف موجود عند الوسم `legacy-go-final`؛ وأقراص VM الخاصة به
غير قابلة للتحويل إلى وقت تشغيل reims-vgpu.
</details>

<a id="documentation"></a>
## التوثيق

<div dir="rtl" align="right">

| Document | Description |
|----------|-------------|
| [ARCHITECTURE.md](docs/ARCHITECTURE.md) | العمليات، وsockets، وإصدارات الـ backend المثبّتة، والحالة ونموذج الأعطال · [العربية](docs/ARCHITECTURE_AR.md) |
| [COMMANDS.md](docs/COMMANDS.md) | كل أمر مع أمثلة · [العربية](docs/COMMANDS_AR.md) |
| [MIGRATION.md](docs/MIGRATION.md) | الانتقال من منتج Go/AMD-VFIO المؤرشف · [العربية](docs/MIGRATION_AR.md) |
| [NATIVE.md](docs/NATIVE.md) | حالة وقت التشغيل، وharness القبول، والحدود · [العربية](docs/NATIVE_AR.md) |
| [RELEASE.md](docs/RELEASE.md) | بوابة العتاد، والحزم، وmanifest التحديث، ووضع الوسوم · [العربية](docs/RELEASE_AR.md) |
| [TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) | أعطال المضيف، وGPU، وVNC، وQMP، والمشاركة، والتحديث، والاسترداد · [العربية](docs/TROUBLESHOOTING_AR.md) |
| [legacy-go/](docs/legacy-go/) | وثائق Go المؤرشفة وسجل التغييرات؛ المصدر عند `legacy-go-final` |

</div>

<a id="contributing"></a>
## المساهمة

1. اعمل fork للمستودع وأنشئ فرعًا (`feature/`، `fix/`، `docs/`، `chore/`).
2. أبقِ `make check` أخضر: التنسيق، وclippy مع رفض التحذيرات، واختبارات
   workspace، وقفل تجزئة الرقع، والـ dry-run للـ backend.
3. أضف مدخلًا في `CHANGELOG.md`.
4. اعمل commit بصيغة `macxvm | <type>: <description>` وافتح pull request مقابل
   `main`. بادئة الإصدار محفوظة لالتزامات الإصدار فقط:
   `macxvm | v1.1.1 | release: ...`.

اقرأ [إرشادات المساهمة](CONTRIBUTING.md) و[مدونة السلوك](CODE_OF_CONDUCT.md).
أبلغ عن المشكلات عبر [GitHub Issues](https://github.com/shadow-x78/macxvm/issues)
وعن مشكلات الأمان عبر [SECURITY.md](SECURITY.md).

<a id="license"></a>
## الترخيص

موزَّع بموجب [ترخيص Apache-2.0](LICENSE). reims-vgpu وQEMU وmetal2vulkan برامج
GPL/LGPL منفصلة تُبنى من مصدر مثبّت ولا تُربط بـ أو تُشحن مع الملف التنفيذي للمضيف
الخاضع لـ Apache-2.0. راجع [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
و`macxvm backend notices`.

Apple وmacOS وMetal وXcode وSimulator علامات تجارية لشركة Apple Inc.
MacXVM مستقل وغير معتمد من Apple.

---

<div align="center">

بُني بواسطة <a href="https://github.com/shadow-x78">shadow-x78</a> ·
[Changelog](CHANGELOG.md) ·
[Security](SECURITY.md)

<sub>&copy; 2026 MacXVM</sub>

</div>
