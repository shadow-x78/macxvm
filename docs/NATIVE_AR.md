<div align="center">

# بيئة التشغيل الأصلية - MacXVM

[![الإصدار](https://img.shields.io/badge/version-1.2.5-2563eb?style=flat-square&logo=semver)](../CHANGELOG.md)
[![الرخصة](https://img.shields.io/badge/license-Apache--2.0-dc2626?style=flat-square)](../LICENSE)
![Rust](https://img.shields.io/badge/rust-1.85%2B-16a34a?style=flat-square&logo=rust)
![المنصة](https://img.shields.io/badge/platform-Linux-9333ea?style=flat-square&logo=linux)

</div>

---

## اللغة

<a href="NATIVE.md">🇬🇧 English</a> · <a href="NATIVE_AR.md">🇸🇦 العربية</a>

---

الحالة: إصدار برمجي 1.2.5؛ وثائق المنتج وCI أصلية. تقرير القبول العتادي على
مضيف NVIDIA المرجعي هو بوابة دعم العتاد.

هذا هو منتج Linux الأصلي. ليس غلافًا ويبًا.

## البنية

```
GTK4 desktop window (macxvm-ui)
        │ RFB frames in · QMP input out
QEMU + reims-vgpu (pinned, built by setup) ── SSH 127.0.0.1 ── macOS 26 guest
        │ Vulkan / NVDEC
NVIDIA GPU

The VNC/QMP/SSH sockets are behind `macxvm-daemon`, the single QMP/VNC/SSH
owner. The desktop and app-window hosts read frames from its frame socket and
send input over its control socket; the daemon serves the control protocol in
`macxvm_daemon::protocol`. The D-Bus surface exposes the same control
operations without changing the ownership model.
```

القواعد:

- daemon واحد لكل مستخدم. لا يوجد daemon بصلاحيات root ولا مساعد setuid.
- `reims-ctl` يملك دليل VM وتعريف VM. ولا يعدّل MacXVM ملف `vm.toml` يدويًا أبدًا.
- يستمع VNC وQMP على مقابس Unix تحت دليل VM، وليس على TCP أبدًا.
- يُعاد توجيه SSH إلى منفذ loopback عشوائي.
- الإطارات وقوائم النوافذ بيانات guest غير موثوقة: يُقيَّد كل طول ومستطيل وstride وحمولة قبل التخصيص.
- يستهلك مضيف النافذة الإطارات داخل العملية؛ ولا تعبر البكسلات D-Bus أبدًا.

## الحالة

```
~/.local/share/reims-ctl/vms/<name>/     # owned by reims-ctl
~/.local/share/macxvm/
  backend/<revision>/                    # built backend + manifest.json
  backend/src/                           # pinned build checkouts
  backend/staging/                       # isolated upstream build tree
  ui.json                                # app registry, settings, shortcuts
  logs/
  diagnostics/
  share/
~/.config/macxvm/                        # user-visible settings
```

لا توجد بيانات اعتماد Apple ولا تعريف VM في حالة MacXVM. وتُحجب الأرقام التسلسلية
ومفاتيح SSH من التشخيصات.

## ما هو موجود الآن

- مساحة عمل Cargo بالحزم الواردة في الخطة: CLI، وdaemon، وbackend، وQMP، وVNC، وwindow، وinput، وguest، وshare، وUI، وxtask.
- `macxvm doctor`: نواة >= 7.2، و`/dev/kvm`، و`/dev/udmabuf`، و`vm.max_map_count`، وVulkan 1.3 مع جهاز NVIDIA، و`nvidia-smi`، ومجموعة kvm، وWayland/X11، ومساحة قرص حرة، و`reims-ctl`، وbackend مبني.
- خطة بناء backend مثبتة: reims-vgpu `3731afd9...`، وQEMU `4571bc5...`، وmetal2vulkan `0b0ac58...`، مع سبع رقع. وتُفحص كل رقعة بـ `git apply --check` وتُكتب بصمة SHA-256 الخاصة بها في manifest backend.
- عميل QMP بـ JSON مقيّد الحجم، وبانيات أحداث الإدخال، ومصافحة، و`stop`/`cont` للإيقاف المؤقت والاستئناف. يخدم QEMU عميل QMP واحدًا في كل مرة؛ وdaemon الخاص بكل VM هو ذلك المالك، وكل أمر يمر عبره.
- عميل RFB بمصافحة مقيّدة، وframebuffer، وترميزات raw/copy-rect/desktop-size، وتحويل BGRX إلى RGBA.
- جدول evdev-to-QKeyCode، وسياسة المعدِّلات، ومحلل JSON لنوافذ guest، ومراسل JXA، واقتباس shell، واكتشاف التطبيقات، ومشاركة WebDAV بمصادقة token.
- `macxvm create|start|stop|status|logs|pause|resume`: VM مملوكة لـ reims-ctl؛ ويضيف `create` المتغير `REIMS_VGPU_WINDOW=0` ومقبس `-vnc unix:` بلا واجهة عبر `reims-ctl set`، فلا يكون لـ guest نافذة QEMU على جانب host.
- `macxvm desktop NAME`: نافذة GTK4 لسطح المكتب الكامل. تُنسخ إطارات VNC إلى `GdkMemoryTexture`؛ ويعود كل من لوحة المفاتيح والمؤشر والأزرار والعجلة عبر QMP. وتُحوِّل النافذة قيم GTK keyvals إلى مواضع evdev ثم إلى QKeyCodes.
- `macxvm clipboard get|set|watch|sync`: نص عادي عبر `pbpaste`/`pbcopy`، بحد أقصى 1 MiB. ويستخدم `sync` إما `wl-clipboard` أو `xclip` مع كاشف تغيير يمنع الحلقات؛ ولا يمحو غياب حافظة host محتوى guest أبدًا.
- `macxvm idle NAME`: إيقاف مؤقت لوحدات vCPU عبر QMP بعد `--pause-after` دون نافذة تطبيق، والاستئناف عند ظهور نافذة، وطلب إطفاء guest بعد `--stop-after`. ويُعامَل مراسل النوافذ الفاشل أو Setup Assistant العامل كنشاط، لا كخمول أبدًا.
- `macxvm camera list|attach|detach`: يسرد عقد V4L2 ويمرر كاميرا مدعومة بـ USB عبر reims-ctl عند الطلب فقط. وتُرفض الكاميرا الافتراضية القائمة على V4L2 وحدها مع بيان السبب؛ ولا يوجد منح تلقائي دائم.
- `macxvm audio status`: يستعلم `system_profiler SPAudioDataType` عن أجهزة الإخراج والإدخال، للتحقق من backend PipeWire الخاص بـ reims-ctl.
- `macxvm audio gui`: يختار مصرف PipeWire/PulseAudio الافتراضي ومصدره على host عبر `pactl`؛ ويستخدم guest backend PipeWire الخاص بـ reims-ctl.
- `macxvm devices NAME`: يعرض إعدادات GPU والشاشة والصوت والشبكة وUSB والقرص النشطة من reims-ctl.
- `macxvm create` و`settings set` يتيحان اختيار GPU، وعدد الشاشات ودقتها، ومتحكم قرص NVMe/AHCI/virtio، والصوت/backend، وشبكة وضع المستخدم وMAC، وخيارات borderless/capture/logs، ومهلة الإيقاف، وبيئة QEMU.
- `macxvm settings show|set` و`macxvm usb`: يبقى reims-ctl مالكًا لـ vCPUs والذاكرة والصوت (بما في ذلك backend PipeWire) وشبكة وضع المستخدم وإعادة توجيه SSH وGPU/الشاشات وتمرير USB. وتُطبَّق الإعدادات عند التشغيل التالي.
- `macxvm share add|remove|show|serve`: جذور WebDAV اختيارية على loopback.
- `macxvm apps launch`: ينتظر حتى 3 ثوانٍ ظهور نافذة، ويبلّغ عن تطبيق في شريط القوائم فقط أو ما زال قيد البدء عندما لا تظهر أي نافذة.
- `macxvm apps list [--refresh]`: فحص مخزَّن (لمدة ساعة واحدة) لـ `/Applications` و`/System/Applications`، مع تمييز تطبيقات النظام وتطبيقات المستخدم.
- `macxvm apps shortcut BUNDLE`: يكتب ملف `.desktop` بأيقونة PNG مخبأة تُجلب عبر `sips`/`qlmanage`.
- `macxvm apps install FILE.dmg|.pkg`: ينسخ المثبِّت إلى guest عبر `scp`، ثم يستخدم `hdiutil`/`installer` هناك؛ ولا تُوصَّل مسارات host أبدًا.
- `macxvm apps list|launch|windows|open`: مكتبة التطبيقات عبر رحلة SSH واحدة، والإطلاق بـ `open -b`، وقائمة نوافذ JXA، ونوافذ rootless: نافذة GTK واحدة لكل نافذة تطبيق في guest، مقصوصة من framebuffer الكامل، مع إزاحة أحداث المؤشر بمقدار أصل guest. وإغلاق نافذة host يخفيها؛ ويبقى تطبيق guest وVM قائمين. ويظل سطح المكتب الكامل متاحًا.
- `macxvm setup`: فحص host -> backend -> VM -> المثبِّت -> التهيئة، مدعومًا بآلة `SetupState` في CLI.
- `macxvm provision` و`macxvm ssh-key`: يولّدان مفتاح Ed25519، ويثبّتانه في guest، ويفعّلان Remote Login، وsudo بلا كلمة مرور، وتسجيل الدخول التلقائي، وإيقاف النوم، وخلفية ثابتة خفيفة، ومراسل نوافذ JXA. العملية idempotent ولا تخزّن كلمة مرور guest أبدًا.
- سياسة خمول مع اختبارات؛ ويصل `Supervisor` في CLI أوامر pause/resume/stop بالعميل الذي يملك VM (مقبس تحكم daemon أو QMP).
- نافذة مدير `macxvm-ui` تعرض حالة VM وإجراءات start/desktop/apps/settings/stop؛ ومثبَّتة كمدخل سطح المكتب.

## البناء والتحقق

```sh
cargo build --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p macxvm-cli -- doctor
cargo run -p macxvm-cli -- doctor --json
cargo run -p macxvm-cli -- backend build --dry-run
```

يوجّه `--backend PATH` (عام) CLI إلى شجرة backend مبنية مسبقًا بدلًا من
`~/.local/share/macxvm/backend/current`.

## بناء backend

```sh
macxvm backend build --yes
macxvm backend verify
macxvm backend notices
```

يستنسخ البناء شجرتَي reims-vgpu وmetal2vulkan المثبتتين، ويطبّق metal2vulkan
المرقّع على reims-vgpu عبر `[patch]` في Cargo، ويجلب `vendor/qemu` عند commit
المثبت، ويطبّق رقع WSM Linux الثلاث، ثم يشغّل `scripts/install-ctl.sh` الخاص بـ
reims-vgpu مع `XDG_DATA_HOME` و`XDG_CACHE_HOME` و`CARGO_INSTALL_ROOT`
و`CARGO_TARGET_DIR` معزولة. ويُنشر كل من `reims-ctl` الناتج وQEMU الخاص به
وmanifest تحت `~/.local/share/macxvm/backend/<revision>/`.

يحتاج البناء إلى قائمة حزم reims-vgpu (glib، pixman، libslirp، libusb، SPICE،
gnutls، أدوات Vulkan، meson/ninja، وما إلى ذلك)، وإلى سلسلة أدوات rust التي
يثبّتها reims-vgpu، ووصول شبكي إلى المستودعات المثبتة. على مضيف المرجع هذا لم
يتمكن البناء الأول من العمل دون تدخل لأن `libslirp-devel` و`libusb1-devel`
و`spice-server-devel` و`meson` مفقودة و`sudo` يتطلب كلمة مرور. يطلب
`macxvm backend build --yes` من مثبِّت upstream تثبيتها؛ شغّله من طرفية تستطيع
رفع الصلاحيات، أو ثبّت الحزم أولًا.

## سطح المكتب الكامل

```sh
macxvm create mac --macos tahoe --start
macxvm desktop mac
```

يعيد `create` توجيه SSH على منفذ loopback حر ويطبعه. ويحتاج `desktop` إلى مقبس
VNC من `create`؛ ولا تملك VM أُنشئت بـ reims-ctl وحدها أي مقبس حتى تتضمن وسائطها
الإضافية المقبس. النافذة سطح واحد لسطح المكتب الكامل؛ وتُفتح نوافذ التطبيقات كل
على حدة عبر `macxvm apps open`.

يقرأ سطح المكتب الإطارات ويرسل الإدخال عبر daemon الخاص بكل VM؛ ولا يفتح QMP
بنفسه أبدًا، لذا تعمل `macxvm pause` و`resume` و`stop` ما دام مفتوحًا.

يستخدم `pause` و`resume` الأمرين `stop`/`cont` في QMP. ويطلب `stop` من reims-ctl
إغلاق guest بأمان. ويتابع `logs` الملف `logs/qemu.log` أو `--serial`.

يشغّل `macxvm daemon start|status|stop NAME` وسيط كل VM أو يوقفه. وتبدأه
أوامر desktop وapp-window تلقائيًا. وتقع مقابس التحكم والإطارات بجوار VM
(`daemon-control.sock`، `daemon-frames.sock`) مع اللجوء إلى دليل runtime عند
المسارات الطويلة.

يُدخل `macxvm share add PATH [--name NAME] [--readonly] [--port N]` دليل host ضمن
المشاركة؛ ويربط `share serve` كل مدخل على loopback عند منفذه الثابت؛ ويُوصّل
`share mount VM` كلًا منها عند `~/MacXVM/<name>` في Finder؛ ويثبّت
`share login VM` وكيل LaunchAgent يوصّلها عند تسجيل الدخول ما دام `share serve`
يعمل. ويصل guest إليها عبر NAT بوضع المستخدم في QEMU عند `10.0.2.2`؛ ويُستخدم token
ككلمة مرور Basic-auth. لا SMB ولا ربط على مستوى الشبكة.

يشغّل `macxvm apps open` مضيف النوافذ rootless. ويحتاج إلى تهيئة SSH وشاشة.
وتحمل نافذة host عنوان نافذة guest؛ وشريط العنوان الخاص بـ guest جزء من الإطار
المقصوص، لذا تظهر زخرفة host فوقه. ولا يسمح Wayland للعميل بتحديد موضع نوافذه:
بل يقرر المركّب (compositor) أين تُفتح كل نافذة تطبيق.

## التهيئة

```sh
macxvm ssh-key                    # create/print the Ed25519 key
macxvm provision mac --ssh-user macxvm
```

يجب أن يكون Remote Login مفعّلًا في guest وأن يكون المفتاح العام في `authorized_keys`
لمستخدم SSH من أجل الاتصال الأول. كما ينشئ `provision --create-user
--password ...` مستخدم guest؛ وتُمرَّر كلمة المرور إلى `sysadminctl` عبر SSH ولا
تُكتب في حالة MacXVM.

## سلوك doctor

- نواة أقدم من 7.2 فشل إلزامي مع ذكر الإصدار المكتشف.
- غياب `/dev/kvm` أو `/dev/udmabuf` أو تعذّر فتحه فشل إلزامي. ويفشل غياب الوصول إلى udmabuf قبل إنشاء أي VM.
- انخفاض `vm.max_map_count` تحذير مع القيمة المقاسة وأمر sysctl.
- يجب أن يكون Vulkan بإصدار 1.3+ وأن يكشف جهاز NVIDIA. وllvmpipe وحده فشل: لا يوجد ادعاء ببديل CPU.
- يجب أن يستجيب `nvidia-smi`. ويُبلَّغ عن عدم تطابق driver/library على أنه فشل، كما هو.
- غياب `reims-ctl` أو backend تحذير: الخطوة التالية هي `macxvm backend build`.
- غياب جلسة Wayland/X11 فشل إلزامي.

## حالة التشغيل

المطبَّق: اكتشاف التطبيقات وإطلاقها وسرد نوافذها مع ذاكرة مؤقتة تُحدَّث كل ساعة،
وتصنيف التطبيقات المدمجة وتطبيقات المستخدم، وأيقونات واختصارات `.desktop`،
وتثبيت `.dmg`/`.pkg` بالنسخ؛ ونوافذ GTK rootless لكل تطبيق؛ ومزامنة حافظة مع كتم
الحلقات؛ ومشاركات WebDAV اختيارية بمنافذ ثابتة، وتوصيل guest ووكيل تسجيل الدخول؛
وتفويض الإعدادات/USB/الصوت/الشبكة إلى reims-ctl؛ وواجهة جهاز صوت واستعلامه؛
ووسيط QMP/VNC/SSH المملوك لـ daemon؛ وتمرير الكاميرا المدعومة بـ USB عند الطلب.

عندما ينتهي بث VNC (إعادة تشغيل guest أو خروج QEMU)، يخرج كل من مضيف desktop ومضيف نوافذ التطبيقات بدلًا من ترك إطارات قديمة. ويُنظِّف غياب مقبس QMP/VNC مقابس daemon
وملف pidfile؛ ويُسقَط مشترك الإطارات الميت؛ ويعيد أي عميل تحكم أو إطارات مغلق خطأً. ويغطي اختبار تكامل الوسيط التحكم وإطارًا وإيقافًا بمقابس QMP/VNC وهمية.

يُعالَج نوم host بإعادة الاتصال: يعيد بث VNC المحاولة ما دام مقبسه موجودًا، وخمسة
فحوص لمقبس مفقود توقف الوسيط وتغلق نوافذ host. ويؤدي أمر QMP الفاشل إلى إعادة
اتصال ومحاولة إعادة واحدة عند الأمر التالي. ولا يحتاج daemon إلى إعادة تشغيل
أبدًا من أجل guest مستأنف.

يستخدم `macxvm idle` مقبس تحكم daemon عندما يكون الوسيط عاملًا، لذا يمكنه
الإيقاف المؤقت والاستئناف جنبًا إلى جنب مع desktop أو نوافذ التطبيقات. وبدون وسيط
يرتد إلى مقبس QMP المباشر.

يحفظ `macxvm settings show|set|gui` تفضيلات MacXVM في
`~/.config/macxvm/settings.json`: الإيقاف المؤقت عند الخمول ومواعيده النهائية،
والتشغيل عند تسجيل الدخول (مدخل XDG autostart)، وSuper/Ctrl-to-Command، وتقليل
الحركة، والصوت، والتسجيل. أما قيم CPU والذاكرة وGPU والقرص والشبكة وbackend الصوت
في VM فلا تزال تمر عبر reims-ctl. ويستخدم `macxvm idle` مواعيد الخمول المخزَّنة
ويرفض العمل عندما يكون pause-on-idle متوقفًا.

يكتب `macxvm diagnose --name NAME` أرشيفًا محجوب البيانات: فحوص host، وmanifest
backend، وreims-ctl doctor/gpus/list، وVulkan/NVIDIA، ومسارات VM، وذيل سجل
QEMU، وحالة daemon، ونوافذ guest، والإعدادات. وتُستبدل الأرقام التسلسلية وOSK
وكلمات المرور وtokens ورؤوس authorization ومفاتيح SSH وأسطر المفاتيح الخاصة
بـ `[redacted]`. ويحمل الأرشيف manifest ملفات SHA-256.

يشغّل `macxvm accept NAME` فحوص العتاد التي يمكن أتمتتها: التحقق من backend،
وحالة VM، ومكتبة التطبيقات وإطلاقها، ورحلة حافظة ذهابًا وإيابًا، وأجهزة صوت guest
ودعم Metal. ويكتب `acceptance/<vm>-<time>.json` ويخرج بقيمة غير صفرية عند فشل
فحص. ويبقى كل من مشاركة Finder ومثلث Metal فحصين يدويين؛ أما اختبار
التعليق/الاستئناف عند نوم host فهو خاص بالعتاد فقط.

استعادة بعد الانهيار: يزيل `macxvm recover NAME` مقابس QMP/VNC/daemon القديمة وملفات pidfile
عندما يكون QEMU قد ذهب، ويحتفظ بمقابس daemon حي، ولا يمس QEMU قيد
التشغيل أبدًا. كما يعيد `macxvm daemon start` إنشاء مقابسه الخاصة.

التحديث الذاتي: يتحقق `macxvm update check --manifest FILE --public-key FILE` من
manifest Ed25519 موقَّع على الإصدار وURL وبصمة SHA-256 لـ artifact. وينزّل
`update apply
--yes` artifact، ويتحقق من بصمته، ويرفض التنفيذ ما دام VM أو
daemon يعمل، ويستبدل الملف التنفيذي الحالي فقط. ولا يُمس قرص VM أبدًا.

التغليف: يبني `cargo xtask package --format rpm|deb|all` الملف
`macxvm-0.1.0-1.x86_64.rpm` أو `macxvm_0.1.0_amd64.deb` مع الملفات التنفيذية
الأربعة، ومدخل سطح المكتب، والأيقونة، والتراخيص، والوثائق الأصلية. ولا يُضمَّن
backend GPU الافتراضي؛ بل يبنيه setup من مصدر مثبت.

تشغيل القبول العتادي هو بوابة الإصدار، وليس فجوة في الشيفرة. ويبقى كل من أيقونة
StatusNotifierItem الاختيارية واستبدال نقل D-Bus للوسيط عملًا مستقبليًا.

## القبول

```sh
macxvm accept mac --app com.apple.Safari
macxvm accept mac --json
```

التقرير JSON: `pass` أو `fail` أو `skip` لكل فحص. وغياب backend أو guest فحص
فاشل، وليس نجاحًا صامتًا. ويجمّع فحص Metal مثلثًا خارج الشاشة ويشغّله في guest؛
ويتطلب Xcode وجود Simulator متاح؛ وتُوصَّل مشاركة قراءة/كتابة، ويُكتب فيها من guest
وتُقرأ على host. ويظل كل من لقطة شاشة Metal HUD والفحوص البصرية/الصوتية
يدويًا.

يقيس `accept --perf-seconds N` معدل الإطارات وزمن الاستجابة من الإدخال إلى الإطار
عبر daemon (بوابتا `>= 55 fps` و`<= 50 ms`). ويكتب `accept --soak-minutes N`
تقرير استقرار تحت `~/.local/share/macxvm/soak/`. ويشغّل `macxvm bench` و
`macxvm soak` القياسات نفسها بشكل مستقل.

## الترخيص

تطبيق host مرخَّص بموجب Apache-2.0. وreims-vgpu وQEMU وmetal2vulkan برامج
GPL/LGPL منفصلة تُبنى من مصدر مثبت عند setup؛ ولا تُربط أبدًا في ملف host
التنفيذي ولا تُشحن في أرشيف إصداره. انظر `NOTICE` و`THIRD_PARTY_NOTICES.md`
و`macxvm backend notices`.

Apple وmacOS وMetal علامات تجارية لشركة Apple Inc. وMacXVM مستقل وغير معتمد من
Apple.
