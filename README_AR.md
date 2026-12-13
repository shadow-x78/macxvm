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

**التوثيق:** [docs/README.md](docs/README.md) · **سجل التغييرات:** [CHANGELOG.md](CHANGELOG.md)

---

## فهرس المحتويات

- [نظرة عامة](#نظرة-عامة)
- [المقارنة](#المقارنة)
- [حالات الاستخدام](#حالات-الاستخدام)
- [المزايا](#المزايا)
- [المتطلبات](#المتطلبات)
- [التثبيت](#التثبيت)
- [الاستخدام](#الاستخدام)
- [المعمارية](#المعمارية)
- [هيكل المشروع](#هيكل-المشروع)
- [الحزم](#الحزم)
- [الحالة على القرص](#الحالة-على-القرص)
- [الاختبار والأداء](#الاختبار-والأداء)
- [الأسئلة الشائعة](#الأسئلة-الشائعة)
- [التوثيق](#التوثيق)
- [المساهمة](#المساهمة)
- [الرخصة](#الرخصة)
- [الإرث](#الإرث)

---

<a id="نظرة-عامة"></a>
## نظرة عامة

يشغّل MacXVM تطبيقات macOS الفردية كنوافذ Linux أصلية. ضيف
[reims-vgpu](https://github.com/steelbrain/reims-vgpu) المثبّت يوفّر Metal عبر
Vulkan على بطاقة NVIDIA؛ وdaemon لكل جهاز ظاهري يملك QMP وVNC وSSH؛ ومضيف
نوافذ GTK4 يعرض نوافذ التطبيقات وسطح المكتب الكامل.

لا يُضمَّن أي شيء من Apple. أنت توفّر وسط تثبيت macOS وتلتزم بشروط Apple.

<a id="المقارنة"></a>
## المقارنة

| الإمكانية | Quickemu | OSX-KVM | UTM | **MacXVM** |
| :--- | :---: | :---: | :---: | :---: |
| مضيف Linux | ✅ | ✅ | ❌ | ✅ |
| سطح مكتب macOS كامل | ✅ | ✅ | ✅ | ✅ |
| نافذة Linux لكل تطبيق macOS | ❌ | ❌ | ❌ | ✅ |
| تطبيقات Metal عبر Vulkan على NVIDIA | ❌ | ⚠️ تمرير مباشر | ❌ | ✅ |
| حافظة نصية في الاتجاهين | ⚠️ يدوي | ⚠️ يدوي | ✅ | ✅ |
| مجلدات المضيف كمشاركات للضيف | ✅ 9p/virtiofs | ✅ virtiofs | ✅ | ✅ WebDAV |
| إيقاف/استئناف عند الخمول واستعادة الانهيار | ❌ | ❌ | ⚠️ | ✅ |
| تحديث ذاتي موقّع | ❌ | ❌ | ✅ | ✅ |

المقارنة محصورة في الإمكانات التي يستهدفها MacXVM. المشاريع الأخرى ممتازة
كمشغّلات أجهزة ظاهرية عامة؛ أما MacXVM فهو تكامل سطح مكتب لكل تطبيق على
مضيفي NVIDIA.

<a id="حالات-الاستخدام"></a>
## حالات الاستخدام

- تشغيل Safari وXcode ومحاكي iOS وأدوات التصميم بجانب تطبيقات Linux.
- بناء واختبار مشاريع macOS على المكتب نفسه الذي يحمل أدوات Linux.
- حصر macOS داخل جهاز ظاهري مع استخدام تطبيقاته كنوافذ أصلية.
- مشاركة مجلد أو الحافظة بين Linux وmacOS دون حزم RDP.
- إعادة إنتاج سطح مكتب macOS والمثبّت والاستعادة داخل نافذة GTK واحدة.

<a id="المزايا"></a>
## المزايا

- **نوافذ تطبيقات بلا جذر** — نافذة GTK لكل نافذة macOS، مقصوصة من إطار
  الضيف مع إعادة توجيه المؤشر ولوحة المفاتيح.
- **سطح مكتب كامل** — نافذة واحدة لـSetup Assistant وFinder وSystem Settings
  وRecovery.
- **مكتبة تطبيقات** — فحص حزم مخزّن، تصنيف نظامي/مستخدم، تشغيل بمعرّف الحزمة،
  أيقونات، اختصارات `.desktop` وتثبيت `.dmg`/`.pkg` بالنسخ.
- **التكامل** — حافظة في الاتجاهين، مشاركات WebDAV محلية اختيارية عند
  `~/MacXVM`، اختيار صوت PipeWire، وتمرير كاميرا V4L2 عبر USB.
- **التشغيل** — ملكية daemon لـQMP/VNC/SSH، إيقاف/استئناف عند الخمول، تحديث
  موقّع، تشخيصات منقّحة، تقارير bench/soak واستعادة المقابس الميتة.
- **مسار NVIDIA** — Vulkan 1.3 و`/dev/udmabuf` و`vm.max_map_count` وبناء
  reims-vgpu وQEMU وmetal2vulkan من إصدارات مثبّتة برقعات مقفلة.
- **الهوية** — اسم عملية `MacXVM`، وأيقونة النافذة، ومدخل سطح المكتب، وسلّم
  أيقونات hicolor كامل من أصول التصميم الموردة.

<a id="المتطلبات"></a>
## المتطلبات

- Linux x86_64 مع KVM و`/dev/kvm` و`/dev/udmabuf` ونواة 7.2 أو أحدث.
- بطاقة NVIDIA مع برنامج Vulkan 1.3 يعمل؛ لا يُدّعى أي مسار عرض عبر المعالج.
- `vm.max_map_count` لا يقل عن 1048576 لتشغيل reims-vgpu.
- GTK4 وCMake وNinja وpkg-config وسلسلة أدوات C واعتماديات بناء reims-vgpu
  (`glib`, `pixman`, `libslirp`, `libusb`, `spice`, `gnutls`, أدوات Vulkan).
- وصول شبكي إلى إصدارات reims-vgpu وQEMU وmetal2vulkan المثبّتة عند أول بناء
  للـbackend.
- وسط تثبيت macOS تملك حق استخدامه.

`macxvm doctor` يبلّغ عن الأعطال الدقيقة قبل إنشاء أي جهاز ظاهري.

<a id="التثبيت"></a>
## التثبيت

### الحزم

نزّل RPM أو DEB من [الإصدارات](https://github.com/shadow-x78/macxvm/releases):

```sh
sudo dnf install ./macxvm-1.1.1-1.x86_64.rpm
sudo apt install ./macxvm_1.1.1_amd64.deb
```

تثبّت الحزمة البرامج ومدخل سطح المكتب والأيقونات والتراخيص والوثائق الأصلية.
لا يُضمَّن backend الرسومي؛ يُبنى من مصدر مثبّت عند الإعداد.

### من المصدر

```sh
git clone https://github.com/shadow-x78/macxvm
cd macxvm
cargo build --release --workspace
make install
```

أو شغّل البرامج من `target/release`. ثم ابنِ الـbackend المثبّت:

```sh
macxvm doctor
macxvm backend build --yes
macxvm backend verify
```

<a id="الاستخدام"></a>
## الاستخدام

```sh
macxvm create mac --macos tahoe --start   # إنشاء الجهاز وتشغيله
macxvm desktop mac                        # إكمال مثبّت macOS
macxvm provision mac                      # مفتاح SSH وRemote Login وsudo والمراسل
macxvm apps list --refresh                # فحص مكتبة تطبيقات الضيف
macxvm apps open mac                      # نوافذ بلا جذر
macxvm daemon start mac                   # الوسيط الذي يستخدمه desktop/apps/idle
macxvm stop mac                           # إيقاف سليم
```

`macxvm setup` يمشي مسار المضيف ← الـbackend ← الجهاز ← المثبّت ← التهيئة
ويطبع الخطوة التالية. `macxvm auto mac --open` ينتظر SSH ثم يهيّئ ويشغّل
الوسيط ويحدّث مكتبة التطبيقات ويفتح النوافذ.

المجالات الشائعة:

| المجال | الأوامر |
|---|---|
| المضيف/الـbackend | `doctor`, `setup`, `backend build\|verify\|notices`, `devices` |
| الجهاز | `create`, `start`, `stop`, `status`, `logs`, `recover` |
| التشغيل | `daemon start\|stop\|status`, `desktop`, `apps open\|list\|launch\|windows\|shortcut\|install` |
| التكامل | `clipboard get\|set\|watch\|sync`, `share add\|remove\|show\|serve\|mount\|login`, `camera list\|attach\|detach`, `audio status\|gui` |
| التفضيلات | `settings show\|set\|gui`, `usb` |
| العمليات | `idle`, `bench`, `soak`, `accept`, `diagnose`, `update check\|apply` |

المرجع الكامل: [docs/COMMANDS.md](docs/COMMANDS.md) · [العربية](docs/COMMANDS_AR.md).

<a id="المعمارية"></a>
## المعمارية

```
نوافذ GTK4: manager / desktop / apps (macxvm-ui, macxvm-cli)
        │ مقبس التحكم (JSON)          │ مقبس الإطارات (ترويسة RGBA + بكسلات)
macxvm-daemon (لكل جهاز ظاهري يعمل)
        │ QMP · VNC · SSH
QEMU + reims-vgpu (مثبّت، يُبنى عند الإعداد)
        │ Vulkan / NVDEC
بطاقة NVIDIA
```

`macxvm-daemon` لكل جهاز ظاهري هو العميل الوحيد لـQMP/VNC/SSH. يعرض مقبس تحكم
JSON ومقبس إطارات RGBA ثنائيًا وواجهة `org.macxvm.Daemon` على ناقل الجلسة؛
ومضيف نوافذ GTK4 يقرأ الإطارات ويرسل الإدخال دون فتح مقابس QEMU. تعريف الجهاز
يبقى لدى `reims-ctl`، والـbackend المثبّت يُبنى داخل دليل بيانات المستخدم.

التفاصيل: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) · [العربية](docs/ARCHITECTURE_AR.md).

<a id="هيكل-المشروع"></a>
## هيكل المشروع

```
crates/
  macxvm-backend/   المسارات والتثبيت والبيان والرقع وwrapper reims-ctl والإعدادات
  macxvm-cli/       شجرة الأوامر وdoctor والتشخيص وسياسة الخمول وbench
  macxvm-daemon/    وسيط الجهاز وبروتوكول التحكم/الإطارات وواجهة D-Bus
  macxvm-guest/     SSH ومكتبة التطبيقات والحافظة والصوت والمثبّت وفحص Metal
  macxvm-input/     مفردات keyval/evdev/QKeyCode والمؤشر
  macxvm-qmp/       عميل QMP وبانيات أحداث الإدخال
  macxvm-share/     خادم WebDAV محلي وسكربتات تركيب الضيف
  macxvm-ui/        GTK4: manager وdesktop ونوافذ التطبيقات والإعدادات والصوت
  macxvm-vnc/       عميل RFB ومخزن الإطارات
  macxvm-window/    أوصاف النوافذ والهندسة
  macxvm-xtask/     مهام البناء والتغليف والأرشيف والـbackend
assets/logo/        البنر والبنر العربي والشعار ومعاينة المشاركة
data/               مدخلات سطح المكتب والأيقونات ومواصفة RPM
debian/             تحكم DEB وسكربتات الصيانة
docs/               المعمارية والأوامر والترحيل وnative والإصدار والدعم
patches/            رقع المنبع مقفلة بالبصمة
third_party/        الإصدارات المثبّتة
```

<a id="الحزم"></a>
## الحزم

```sh
cargo xtask package --format rpm
cargo xtask package --format deb
cargo xtask package --format all
cargo xtask source
```

تظهر المخرجات في `target/package/`.

<a id="الحالة-على-القرص"></a>
## الحالة على القرص

```
~/.local/share/reims-ctl/vms/<name>/   # دليل الجهاز لدى reims-ctl
~/.local/share/macxvm/backend/<rev>/   # الـbackend المثبّت + البيان
~/.local/share/macxvm/
  logs/ diagnostics/ acceptance/ soak/ apps/ icons/ share/
~/.config/macxvm/settings.json         # التفضيلات المحلية
```

لا توجد اعتمادات Apple ولا تعريف جهاز داخل حالة MacXVM.

<a id="الاختبار-والأداء"></a>
## الاختبار والأداء

بوابة العتاد تتطلب مضيف NVIDIA المرجعي وbackend مبنيًا وضيف macOS 26.4 أو
أحدث. تغطي التثبيت والإقلاع وإعادة التشغيل وMetal وSafari وXcode ومحاكي iOS
والبث (≥55 إطارًا/ث و≤50 مللي ثانية من الإدخال إلى الإطار) والحافظة
والمشاركات والصوت والإيقاف/الاستئناف وإعادة تشغيل المضيف وWayland GNOME/KDE
وX11 وNVDEC وsoak لأربع ساعات.

`macxvm accept` يشغّل مثلث Metal وفحص Xcode/Simulator وجولة WebDAV قراءة
وكتابة؛ تبقى لقطة Metal HUD والفحوص البصرية يدوية.
انظر [docs/NATIVE.md](docs/NATIVE.md) · [العربية](docs/NATIVE_AR.md).

<a id="الأسئلة-الشائعة"></a>
## الأسئلة الشائعة

**هل يشحن MacXVM نظام macOS؟**
لا. لا يشحن أي برمجيات أو firmware أو محمّل إقلاع أو مثبّت أو مفاتيح من Apple.
أنت توفّر وسط التثبيت وتلتزم بشروط Apple.

**أي بطاقات الرسوميات مدعومة؟**
يستهدف التشغيل بطاقات NVIDIA مع Vulkan 1.3 و`/dev/udmabuf`. لا يوجد مسار
عرض عبر المعالج.

**Wayland أم X11؟**
كلاهما. نوافذ GTK4 أصلية على Wayland وX11؛ وعرض الضيف قائم على الإطارات ولا
يعتمد على مُركّب المضيف.

**لماذا daemon؟**
QEMU يخدم عميل QMP واحدًا. الوسيط يرتّب QMP وVNC وSSH كي لا تتنازع نوافذ سطح
المكتب والتطبيقات وسياسة الخمول والأوامر والقياسات على المقابس.

**أين مصادر الـbackend؟**
reims-vgpu وQEMU وmetal2vulkan تُستنسخ وتُبنى من إصدارات مثبّتة عند
`macxvm backend build`؛ ولا تُضمَّن في برنامج المضيف Apache-2.0.
`macxvm backend notices` يطبع التزامات GPL/LGPL.

**هل أستطيع استخدام جهاز AMD/VFIO قديم؟**
لا. تنفيذ Go/AMD-VFIO المؤرشف عند وسم `legacy-go-final`؛ أقراص أجهزته غير
قابلة للتحويل إلى تشغيل reims-vgpu.

<a id="التوثيق"></a>
## التوثيق

| الوثيقة | English | العربية |
| --- | --- | --- |
| الفهرس | [docs/README.md](docs/README.md) | [docs/README_AR.md](docs/README_AR.md) |
| المعمارية | [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | [docs/ARCHITECTURE_AR.md](docs/ARCHITECTURE_AR.md) |
| الأوامر | [docs/COMMANDS.md](docs/COMMANDS.md) | [docs/COMMANDS_AR.md](docs/COMMANDS_AR.md) |
| الترحيل | [docs/MIGRATION.md](docs/MIGRATION.md) | [docs/MIGRATION_AR.md](docs/MIGRATION_AR.md) |
| التشغيل الأصلي | [docs/NATIVE.md](docs/NATIVE.md) | [docs/NATIVE_AR.md](docs/NATIVE_AR.md) |
| الإصدار | [docs/RELEASE.md](docs/RELEASE.md) | [docs/RELEASE_AR.md](docs/RELEASE_AR.md) |
| حل المشكلات | [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) | [docs/TROUBLESHOOTING_AR.md](docs/TROUBLESHOOTING_AR.md) |

<a id="المساهمة"></a>
## المساهمة

اقرأ [CONTRIBUTING.md](CONTRIBUTING.md). قبل طلب السحب:

```sh
make check
```

يشغّل هذا التنسيق وclippy مع رفض التحذيرات واختبارات الـworkspace وقفل بصمات
الرقع وتجربة بناء الـbackend. تتبع الالتزامات نمط الإصدار في هذا المستودع:

```
macxvm | v1.1.1 | fix: keep the VNC socket owner-only
```

بلاغات الأمان: [SECURITY.md](SECURITY.md).

<a id="الرخصة"></a>
## الرخصة

برنامج المضيف Apache-2.0 (انظر [LICENSE](LICENSE) و[NOTICE](NOTICE)).
reims-vgpu وQEMU وmetal2vulkan برامج GPL/LGPL منفصلة تُبنى من مصدر مثبّت ولا
تُربط أو تُشحن مع برنامج المضيف Apache-2.0. انظر
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) و`macxvm backend notices`.

مراسل النوافذ مشتق من كود ضيف WSM تحت Apache-2.0؛ الاعتماد محفوظ في
[NOTICE](NOTICE) وفي مراسل JXA.

Apple وmacOS وMetal وXcode وSimulator علامات تجارية لشركة Apple Inc.
MacXVM مستقل وغير معتمد من Apple.

<a id="الإرث"></a>
## الإرث

تنفيذ Go/AMD-VFIO مؤرشف عند وسم `legacy-go-final`. مصادره ووثائقه وسجل تغييراته
وسياسة أمنه ودليل مساهمته قابلة للاستعادة من ذلك الوسم؛ ونسخ الوثائق في
[docs/legacy-go/](docs/legacy-go/).
