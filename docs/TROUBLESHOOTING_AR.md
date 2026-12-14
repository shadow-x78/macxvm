<div align="center">

# استكشاف الأخطاء وإصلاحها - MacXVM

[![الإصدار](https://img.shields.io/badge/version-1.2.5-2563eb?style=flat-square&logo=semver)](../CHANGELOG.md)
[![الرخصة](https://img.shields.io/badge/license-Apache--2.0-dc2626?style=flat-square)](../LICENSE)
![Rust](https://img.shields.io/badge/rust-1.85%2B-16a34a?style=flat-square&logo=rust)
![المنصة](https://img.shields.io/badge/platform-Linux-9333ea?style=flat-square&logo=linux)

</div>

---

## اللغة

<a href="TROUBLESHOOTING.md">🇬🇧 English</a> · <a href="TROUBLESHOOTING_AR.md">🇸🇦 العربية</a>

---

ابدأ بـ `macxvm doctor` و`macxvm daemon status NAME`. ويجمع `macxvm diagnose`
الأدلة نفسها، بعد تنقيحها، في أرشيف.

## إخفاقات doctor

- **Kernel أقدم من 7.2** — حدّث Kernel؛ يحتاج reims-vgpu إلى سلوك udmabuf/map-count
  الأحدث.
- **تعذّر فتح `/dev/kvm` أو `/dev/udmabuf`** — أضف المستخدم إلى `kvm`، وتحقق
  من وحدة النواة/قاعدة udev، ثم سجّل الدخول مجددًا. يفشل الإعداد قبل إنشاء VM.
- **`vm.max_map_count` منخفض** — `sudo sysctl -w vm.max_map_count=1048576` وثبّته
  في `/etc/sysctl.d/`.
- **Vulkan 1.3 مفقود أو llvmpipe فقط** — ثبّت/أصلح تعريف NVIDIA؛ لا يملك MacXVM
  بديلًا على CPU. أعد التشغيل بعد تحديث تعريف/وحدة Kernel.
- **فشل `nvidia-smi`** — تختلف إصدارات تعريف مساحة المستخدم وKernel؛ أصلح
  التعريف قبل المتابعة.
- **لا توجد جلسة Wayland/X11** — شغّل manager/desktop من الجلسة الرسومية، لا من
  TTY أو خدمة بلا واجهة.
- **تبعيات backend مفقودة** — ثبّت قائمة reims-vgpu (glib، pixman، libslirp،
  libusb، SPI CE، gnutls، أدوات Vulkan، CMake/Ninja). ويستطيع `backend build
  --yes` تثبيتها من طرفية باستخدام sudo.

## Backend

يستنسخ `macxvm backend build --yes` تثبيتات غير قابلة للتغيير، ويطبّق الرقع السبع
عبر `git apply --check`، وينشر manifest. أي فشل في رقعة أو تبعية مفقودة يوقف
العملية قبل النشر؛ ويبقى backend السابق.

يتحقق `macxvm backend verify` من manifest و`reims-ctl doctor` و`reims-ctl
gpus` وجهاز QEMU وVulkan. لا يُضمَّن backend في الحزم؛ بل يُبنى وقت الإعداد داخل
دليل بيانات المستخدم.

## الإطارات سوداء أو سطح المكتب يتوقف

قد يقبل خادم VNC المثبّت في QEMU عميل RFB ثم يغلق بعد ترويسة التحديث. ينشر daemon
إطارات `screendump` عبر QMP كبديل احتياطي؛ وتبقى شاشة guest تفاعلية عبر إدخال
QMP. إذا كانت نافذة سطح المكتب فارغة، فأعد تشغيل `macxvm daemon` وأعد فتح `macxvm
desktop`. يرسل عميل VNC الآن إصدار RFB وتنسيق بكسلات بترتيب صحيح؛ وتتوفر لقطات
QMP الخام للتشخيص.

## مقبس VNC مفقود

لا يملك VM الذي أنشأه reims-ctl مباشرةً مقبس VNC. أنشئه باستخدام `macxvm create`
(الذي يضيف `-vnc unix:<vm>/vnc.sock` و`REIMS_VGPU_WINDOW=0`)، أو أضف تلك الوسائط
الإضافية عبر reims-ctl. لا يمكن تحويل أجهزة AMD/VFIO VM الموجودة.

## Daemon وQMP

يقبل QEMU عميل QMP واحدًا. وdaemon هو ذلك العميل؛ لا تشغّل أداة QMP منفصلة على
VM نفسه بينما daemon أو desktop مفتوح. استخدم `macxvm pause` أو `resume` أو
`stop` أو `bench` أو `idle`.

إذا لم يبدأ daemon، فتحقق من أن VM يعمل، وأن مفتاح SSH موجود، وأن VM لديه تمرير
SSH. اقرأ `~/.local/share/reims-ctl/vms/<name>/logs/daemon.log`. ويزيل `macxvm
recover NAME` المقابس القديمة بعد انهيار؛ ولا يمس أبدًا QEMU الحي.

## نافذة سوداء أو قديمة

`macxvm recover NAME`، ثم أعد فتح desktop. إعادة تشغيل guest تغلق بث VNC وتُنهي
نوافذ host؛ ونوم host يعيد اتصال VNC ما دام المقبس موجودًا. إذا أُعيد ضبط تعريف
NVIDIA، فتحقق من `macxvm doctor` و`macxvm backend verify` قبل إعادة الفتح.

## الحافظة

يحتاج `clipboard sync` إلى `wl-clipboard` أو `xclip` على host وإلى SSH عامل. كل
رصد يُكتم ضد الحلقات؛ وحافظة host المفقودة لا تمحو guest أبدًا. حد 1 MiB مقصود؛
ولا تُدعم الصور/RTF بعد.

## المشاركات

يجب أن يكون `share serve` قيد التشغيل أثناء تركيب guest للمشاركات. المشاركات عبر
loopback فقط؛ ويصل إليها guest على `10.0.2.2`. الرمز token هو كلمة مرور
Basic-auth. `share mount NAME` عديم الأثر عند التكرار؛ و`share login NAME` يثبّت
LaunchAgent. ومشاركة للقراءة فقط ترفض PUT/MKCOL/DELETE.

## الكاميرا

لا يمكن تسليم إلا كاميرا V4L2 مدعومة عبر USB إلى reims-ctl. كاميرا افتراضية V4L2
فقط تُرفض صراحةً؛ وجسر الكاميرا الافتراضية ليس جزءًا من هذا الإصدار. افصلها عندما
لا يعود التطبيق بحاجة إليها.

## التحديث

يحتاج `update apply` إلى المفتاح العام Ed25519 وإلى manifest موقّع على الإصدار
وURL وSHA-256 للأثر. يرفض العمل أثناء تشغيل VM أو daemon ويستبدل الملف التنفيذي
فقط؛ ولا يمس قرص VM أبدًا. وإذا فشل التوقيع أو التجزئة، فلا يتغير شيء.

## القبول

يكتب `macxvm accept NAME` تقريرًا حتى عند غياب backend أو VM؛ وتفشل تلك الصفوف
بدلًا من إجهاض العملية. يصرّف/يشغّل مثلث Metal، ويتحقق من Xcode ومن محاكٍ متاح،
ويركّب مشاركة قراءة/كتابة ليكتب guest ويقرأ host. لقطة Metal HUD وفحوص
الصورة/الصوت يدوية. شغّل `accept --perf-seconds 10` على host NVIDIA المرجعي بعد
التثبيت.
