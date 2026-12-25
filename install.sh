#!/bin/sh
# Installs KeyXtend on a Linux PC, updates it, or removes it with --remove (ADR-0112). It is all functions and only the
# last command calls one, so half a download does nothing.
set -eu

# `cargo xtask dist linux` fills in each name between two marks, and no variable of the person's changes one. First the
# version, in Debian's form, and where its files are.
VERSION='1.0.0'
ADDRESS='https://github.com/sami-rajichi/KeyXtend/releases/download/v1.0.0/'
WEBSITE='https://sami-rajichi.github.io/KeyXtend/'
# The package and the folder's archive: each one's name, the SHA-256 it must have before anything opens it, its bytes, and
# the KiB of free space it needs. The copy of this script that stays in the folder has none, so it can only remove.
PACKAGE='KeyXtend-1.0.0-amd64.deb'
PACKAGE_SUM='7836a03b28c68125d4331f8ea81b5c9de246e68de8567b43193388ed6e0ce976'
PACKAGE_SIZE='54264168'
PACKAGE_ROOM='52993'
FOLDER='KeyXtend-1.0.0-x86_64.tar.xz'
FOLDER_SUM='9b912d37ad494c20b439fdb0b1026fc8b788515c16b2507f4e30ed65e9a680b7'
FOLDER_SIZE='52698492'
FOLDER_ROOM='259699'
# What the PC must be: its processor, its C library, and that library's package, which tells that apt keeps this system.
CPU='x86_64'
GLIBC='2.35'
LIBC='libc6:amd64'
# The seconds apt waits for another install, a download may stand still, and a copy that runs may still hold a file.
WAIT='120'
STALL='30'
HOLD='5'
# How often a download is tried, and the seconds between two tries.
TRIES='5'
PAUSE='5'
# The program, the person's folder of data, and, in their home, the program's folder and the commands'.
APP='keyxtend'
DATA='KeyXtend'
ROOT='.local/opt/keyxtend'
COMMANDS='.local/bin'
# In the folder: this script's copy, and what desktops read, which goes under the person's own data folder.
KEPT='install.sh'
SHARE='share'
ICONS='icons/hicolor'
# The start at sign-in in the person's settings folder, and how a desktop's own page turns one off (ADR-0110).
ENTRY='autostart/keyxtend.desktop'
OFF='^(Hidden=true|X-GNOME-Autostart-enabled=false)$'
# The mouse rule the app's own setup writes (ADR-0100).
RULE='/etc/udev/rules.d/70-keyxtend-input.rules'

me='' mine='' work='' told='' right=''

in_en() {
    t_admin="KeyXtend is installed for everyone, so only an administrator can remove it, with this command:"
    t_aside="Your earlier copy is whole in this folder, and the same command puts it back in its place:"
    t_busy="This command is already running, perhaps in another window. Wait until it is done, then run it again."
    t_changed="If KeyXtend is open, quit it, then start it again. Its files have moved, so a part you have not used yet may not open."
    t_closed="KeyXtend needs this folder, but cannot write to it. Run the same command again once your account can, or you have moved it away:"
    t_cpu="KeyXtend works only on a 64-bit Linux with an Intel or AMD processor."
    t_data="Your settings and saved data stay here, in case you come back:"
    t_download="Downloading KeyXtend 1.0.0..."
    t_everyone="Installing KeyXtend for everyone on this PC..."
    t_failed="This did not finish. Run the same command again."
    t_glibc="This Linux is too old for KeyXtend, or of another kind. It needs glibc 2.35 or newer, as Ubuntu 22.04 has."
    t_half="Your system did not finish the install; it says why above."
    t_home="This account has no home folder that KeyXtend can use."
    t_installed="KeyXtend 1.0.0 is installed."
    t_kept="This copy can only remove KeyXtend. To install or update it, take the command from this page:"
    t_keyboard="If you have no keyboard, open your desktop's own on-screen keyboard first."
    t_lacks="Something that KeyXtend needs to start is missing from your system. Add it with your system's package manager:"
    t_later="To remove KeyXtend later, run this:"
    t_left="This part of KeyXtend could not be deleted:"
    t_mb="MB"
    t_newer="A newer KeyXtend is already installed, so nothing changed. To go back to 1.0.0, remove the newer one first."
    t_no_download="The download did not finish. Check the internet connection, then run the same command again."
    t_none="KeyXtend is not installed here."
    t_open="To start it, open the applications menu and choose KeyXtend."
    t_own="Installing KeyXtend in your own folder..."
    t_packaged="KeyXtend is already installed for everyone on this PC. To update it, run the command alone, with no word after it."
    t_password="If your system asks for your password, you may see nothing while you type it."
    t_refused="KeyXtend was not installed for everyone, so it goes into your own folder instead."
    t_removed="KeyXtend is removed."
    t_removing="Removing KeyXtend..."
    t_retry="The download stopped. Trying again..."
    t_root="Run this with your own account, without sudo. If it needs an administrator, it asks for the password itself."
    t_rule="One file of the mouse help is left, which only an administrator can delete, with this command:"
    t_space="There is not enough free space. KeyXtend needs:"
    t_taken="KeyXtend needs to put a file here, but something else is in its place. Run the same command again once you have moved this away:"
    t_tool="This PC lacks a small program that the install needs. Run the same command again once your system's package manager has added it:"
    t_update="KeyXtend is installed for everyone, so only an administrator can update it. Become the administrator with this command, then run the same command as before:"
    t_updated="If KeyXtend is open, it goes on as it is. For the new version, quit it, then start it again."
    t_usage="This takes nothing, or one of these words: the first installs only in your own folder, the second removes KeyXtend."
    t_wrong_file="The downloaded file is not the one we published, so it was thrown away. Run the same command again later."
}
in_fr() {
    t_admin="KeyXtend est installé pour tous : seul un administrateur peut le supprimer, avec cette commande :"
    t_aside="Votre copie précédente est intacte dans ce dossier, et la même commande la remet à sa place :"
    t_busy="Cette commande est déjà en cours, peut-être dans une autre fenêtre. Attendez qu'elle se termine, puis relancez-la."
    t_changed="Si KeyXtend est ouvert, quittez-le, puis relancez-le. Ses fichiers ont changé de place : une partie que vous n'avez pas encore utilisée pourrait ne pas s'ouvrir."
    t_closed="KeyXtend a besoin de ce dossier, mais ne peut pas y écrire. Relancez la même commande quand votre compte le pourra, ou que vous aurez déplacé ce dossier :"
    t_cpu="KeyXtend fonctionne seulement sur un Linux 64 bits avec un processeur Intel ou AMD."
    t_data="Vos réglages et vos données enregistrées restent ici, si vous revenez un jour :"
    t_download="Téléchargement de KeyXtend 1.0.0..."
    t_everyone="Installation de KeyXtend pour tous sur ce PC..."
    t_failed="L'opération n'est pas terminée. Relancez la même commande."
    t_glibc="Ce Linux est trop ancien pour KeyXtend, ou d'un autre type. Il faut glibc 2.35 ou une version plus récente, comme dans Ubuntu 22.04."
    t_half="Votre système n'a pas terminé l'installation ; il dit pourquoi ci-dessus."
    t_home="Ce compte n'a pas de dossier personnel que KeyXtend puisse utiliser."
    t_installed="KeyXtend 1.0.0 est installé."
    t_kept="Cette copie peut seulement supprimer KeyXtend. Pour l'installer ou le mettre à jour, prenez la commande sur cette page :"
    t_keyboard="Si vous n'avez pas de clavier, ouvrez d'abord le clavier visuel de votre bureau."
    t_lacks="Il manque à votre système quelque chose dont KeyXtend a besoin pour démarrer. Ajoutez-le avec le gestionnaire de paquets de votre système :"
    t_later="Pour supprimer KeyXtend plus tard, lancez ceci :"
    t_left="Cette partie de KeyXtend n'a pas pu être supprimée :"
    t_mb="Mo"
    t_newer="Une version plus récente de KeyXtend est déjà installée : rien n'a changé. Pour revenir à la version 1.0.0, supprimez d'abord la plus récente."
    t_no_download="Le téléchargement n'a pas abouti. Vérifiez la connexion à Internet, puis relancez la même commande."
    t_none="KeyXtend n'est pas installé ici."
    t_open="Pour le démarrer, ouvrez le menu des applications et choisissez KeyXtend."
    t_own="Installation de KeyXtend dans votre dossier personnel..."
    t_packaged="KeyXtend est déjà installé pour tous sur ce PC. Pour le mettre à jour, lancez la commande seule, sans aucun mot après elle."
    t_password="Si votre système demande votre mot de passe, il se peut que rien ne s'affiche pendant que vous le tapez."
    t_refused="KeyXtend n'a pas été installé pour tous : il va donc dans votre dossier personnel."
    t_removed="KeyXtend est supprimé."
    t_removing="Suppression de KeyXtend..."
    t_retry="Le téléchargement s'est interrompu. Nouvel essai..."
    t_root="Lancez cette commande avec votre propre compte, sans sudo. S'il faut un administrateur, elle demande elle-même le mot de passe."
    t_rule="Il reste un fichier de l'aide à la souris, que seul un administrateur peut supprimer, avec cette commande :"
    t_space="Il n'y a pas assez d'espace libre. Il faut à KeyXtend :"
    t_taken="KeyXtend doit mettre un fichier ici, mais quelque chose d'autre occupe sa place. Relancez la même commande après avoir déplacé cet élément :"
    t_tool="Il manque à ce PC un petit programme dont l'installation a besoin. Relancez la même commande quand votre gestionnaire de paquets aura ajouté ce programme :"
    t_update="KeyXtend est installé pour tous : seul un administrateur peut le mettre à jour. Devenez administrateur avec cette commande, puis relancez la même commande que tout à l'heure :"
    t_updated="Si KeyXtend est ouvert, il continue tel quel. Pour la nouvelle version, quittez-le, puis relancez-le."
    t_usage="Cette commande n'attend rien, ou l'un de ces mots : le premier installe seulement dans votre dossier personnel, le second supprime KeyXtend."
    t_wrong_file="Le fichier téléchargé n'est pas celui que nous avons publié : il a été supprimé. Relancez la même commande plus tard."
}
in_ar() {
    t_admin="تم تثبيت KeyXtend لجميع المستخدمين، ولا يستطيع إزالته إلا المسؤول، بهذا الأمر:"
    t_aside="نسختك السابقة سليمة في هذا المجلد، والأمر نفسه يعيدها إلى مكانها:"
    t_busy="هذا الأمر قيد التشغيل بالفعل، ربما في نافذة أخرى. انتظر حتى ينتهي، ثم شغّله من جديد."
    t_changed="إذا كان KeyXtend مفتوحًا، فأنهِه ثم شغّله من جديد. لقد انتقلت ملفاته إلى مكان آخر، وقد لا يُفتح جزء لم تستخدمه بعد."
    t_closed="يحتاج KeyXtend إلى هذا المجلد، لكنه لا يستطيع الكتابة فيه. شغّل الأمر نفسه مرة أخرى بعد أن تسمح لحسابك بذلك، أو تنقل هذا المجلد إلى مكان آخر:"
    t_cpu="يعمل KeyXtend فقط على نظام Linux بإصدار 64 بت مع معالج من Intel أو AMD."
    t_data="تبقى إعداداتك وبياناتك المحفوظة هنا، إن عدت يومًا:"
    t_download="جارٍ تنزيل KeyXtend 1.0.0..."
    t_everyone="جارٍ تثبيت KeyXtend لجميع مستخدمي هذا الكمبيوتر..."
    t_failed="لم تكتمل العملية. شغّل الأمر نفسه مرة أخرى."
    t_glibc="هذا النظام قديم جدًا على KeyXtend أو من نوع آخر. يحتاج KeyXtend إلى glibc بالإصدار 2.35 أو أحدث، كما في Ubuntu 22.04."
    t_half="لم يُكمل نظامك التثبيت، والسبب مذكور أعلاه."
    t_home="ليس لهذا الحساب مجلد شخصي يستطيع KeyXtend استخدامه."
    t_installed="تم تثبيت KeyXtend 1.0.0."
    t_kept="تستطيع هذه النسخة إزالة KeyXtend فقط. لتثبيته أو تحديثه، خذ الأمر من هذه الصفحة:"
    t_keyboard="إذا لم تكن لديك لوحة مفاتيح، فافتح أولًا لوحة المفاتيح التي يعرضها سطح مكتبك على الشاشة."
    t_lacks="ينقص نظامك شيء يحتاج إليه KeyXtend ليعمل. أضفه بمدير الحزم في نظامك:"
    t_later="لإزالة KeyXtend لاحقًا، شغّل هذا الأمر:"
    t_left="تعذّر حذف هذا الجزء من KeyXtend:"
    t_mb="ميغابايت"
    t_newer="توجد نسخة أحدث من KeyXtend مثبّتة بالفعل، فلم يتغيّر شيء. للعودة إلى الإصدار 1.0.0، أزل النسخة الأحدث أولًا."
    t_no_download="لم يكتمل التنزيل. تحقّق من الاتصال بالإنترنت، ثم شغّل الأمر نفسه مرة أخرى."
    t_none="لا توجد نسخة من KeyXtend مثبّتة هنا."
    t_open="لتشغيله، افتح قائمة التطبيقات واختر KeyXtend."
    t_own="جارٍ تثبيت KeyXtend في مجلدك الشخصي..."
    t_packaged="سبق تثبيت KeyXtend لجميع مستخدمي هذا الكمبيوتر. لتحديثه، شغّل الأمر وحده، من دون أي كلمة بعده."
    t_password="إذا طلب نظامك كلمة المرور، فقد لا ترى شيئًا أثناء كتابتها."
    t_refused="لم يُثبَّت KeyXtend لجميع المستخدمين، ولذلك سيُثبَّت في مجلدك الشخصي."
    t_removed="تمت إزالة KeyXtend."
    t_removing="جارٍ إزالة KeyXtend..."
    t_retry="توقّف التنزيل. جارٍ المحاولة مرة أخرى..."
    t_root="شغّل هذا الأمر بحسابك الشخصي، من دون sudo. وإذا احتاج إلى المسؤول، فسيطلب كلمة المرور بنفسه."
    t_rule="بقي ملف واحد يخص مساعدة الماوس، ولا يستطيع حذفه إلا المسؤول، بهذا الأمر:"
    t_space="لا توجد مساحة خالية كافية. يحتاج KeyXtend إلى:"
    t_taken="يحتاج KeyXtend إلى وضع ملف هنا، لكن شيئًا آخر موجود في مكانه. شغّل الأمر نفسه مرة أخرى بعد أن تنقل هذا العنصر إلى مكان آخر:"
    t_tool="ينقص هذا الكمبيوتر برنامج صغير يحتاج إليه التثبيت. شغّل الأمر نفسه مرة أخرى بعد أن يضيف مدير الحزم هذا البرنامج:"
    t_update="تم تثبيت KeyXtend لجميع المستخدمين، ولا يستطيع تحديثه إلا المسؤول. ادخل بحساب المسؤول بهذا الأمر، ثم شغّل الأمر السابق نفسه مرة أخرى:"
    t_updated="إذا كان KeyXtend مفتوحًا، فسيواصل العمل كما هو. للحصول على النسخة الجديدة، أنهِه ثم شغّله من جديد."
    t_usage="يعمل هذا الأمر وحده، أو مع إحدى هاتين الكلمتين: الأولى للتثبيت في مجلدك الشخصي فقط، والثانية لإزالة KeyXtend."
    t_wrong_file="الملف الذي نُزّل ليس الملف الذي نشرناه، ولذلك حُذف. شغّل الأمر نفسه مرة أخرى لاحقًا."
}

say() { printf '%s\n' "$@"; }

# Says the rest and ends with the code $1.
stop() {
    code=$1
    shift
    told=yes
    say "$@" >&2
    exit "$code"
}

# Speaks the system's language. A text screen without a desktop cannot write Arabic; a terminal that can is asked to
# start such a line at the right.
speak() {
    lang=${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}
    lang=${lang%%[!a-z]*}
    case $lang in
    fr | ar) ;;
    *) lang=en ;;
    esac
    [ "$lang ${TERM:-}" != 'ar linux' ] || lang=en
    "in_$lang"
    if [ "$lang" = ar ] && [ -t 1 ]; then
        printf '\033[?2501h'
        right=yes
    fi
}

has() { command -v "$1" >/dev/null 2>&1; }

# Stops with the code $2 unless the PC has the program $1.
need() { has "$1" || stop "$2" "$t_tool" "  $1"; }

# True when the version $1 is $2 or newer.
at_least() {
    order=0
    printf '%s\n' "$2" "$1" | sort -VC || order=$?
    [ "$order" -lt 2 ] || exit 1
    return "$order"
}

# The folder $1 when it is a whole path, else $2, as the desktops' own rule says.
whole() {
    case $1 in
    /*) say "$1" ;;
    *) say "$2" ;;
    esac
}

# Who runs it, and where everything of theirs lies. By way of sudo, the home would be another's.
places() {
    who=$(id -u)
    [ "$who" != 0 ] || [ "${SUDO_USER:-root}" = root ] || stop 16 "$t_root"
    case ${HOME:-} in
    *[[:cntrl:]]*) stop 23 "$t_home" ;;
    /*) ;;
    *) stop 23 "$t_home" ;;
    esac
    [ -d "$HOME" ] || stop 23 "$t_home"
    # The same home may be written with more slashes another day.
    HOME=$(printf '%s\n' "$HOME" | sed 's|//*|/|g; s|\(.\)/$|\1|')
    root=$HOME/$ROOT
    opt=${root%/*}
    link=$HOME/$COMMANDS/$APP
    data=$(whole "${XDG_DATA_HOME:-}" "$HOME/.local/share")
    config=$(whole "${XDG_CONFIG_HOME:-}" "$HOME/.config")
    start=$config/$ENTRY
    temp=$(whole "${TMPDIR:-}" /tmp)
}

# Stops on a PC that cannot run it, or that lacks what every install needs.
suits() {
    bits=$(getconf LONG_BIT 2>/dev/null) || bits=64
    cpu=$(uname -m)
    if [ "$cpu" != "$CPU" ] || [ "$bits" != 64 ]; then stop 10 "$t_cpu"; fi
    libc=$(getconf GNU_LIBC_VERSION 2>/dev/null) || libc=''
    at_least "${libc#glibc }" "$GLIBC" || stop 11 "$t_glibc"
    curls || need wget 12
    need sha256sum 14
}

# What dpkg says of the package $1: 1 where it does not know it, and more where it cannot tell.
state() { has dpkg-query && dpkg-query -W -f "\${db:Status-Status}" "$1" 2>/dev/null; }

# True when dpkg keeps this system.
keeps() { [ "$(state "$LIBC" || :)" = installed ]; }

# True when the package is here, a half-installed one too. Where dpkg keeps the system it must be able to tell.
packaged() {
    known=$(state "$APP") || [ $? = 1 ] || ! keeps || exit 1
    case $known in
    '' | not-installed | config-files) return 1 ;;
    esac
}

# True when apt keeps this system and there is a way to become its administrator.
fits() { keeps && has apt-get && { [ "$who" = 0 ] || has sudo; }; }

# The version that is here now: the package's, else the one the script kept in the person's folder names.
version() {
    if packaged; then
        dpkg-query -W -f "\${Version}" "$APP"
    elif [ -f "$root/$KEPT" ]; then
        sed -n "s/^VERSION='\(.*\)'\$/\1/p" "$root/$KEPT"
    fi
}

# Runs the rest as the administrator; sudo itself asks for the password, which may have to be typed before KeyXtend is
# there. Only when it will ask, the first time or once its pass ran out, a person reads of it. That look reads nothing, as
# the text on its way in is for the command.
admin() {
    if [ "$who" = 0 ]; then
        "$@"
        return
    fi
    has sudo || return 1
    sudo -n true </dev/null 2>/dev/null || say "$t_password" "$t_keyboard"
    sudo "$@"
}

# Prints the command $1 as an administrator has to type it: without sudo, with root's own password and paths.
typed() { if has sudo; then say "  sudo $1"; else say "  su - -c '$1'"; fi; }

# Has apt do the rest without a question, once no other install runs.
apt() { admin env DEBIAN_FRONTEND=noninteractive apt-get -qq -o "DPkg::Lock::Timeout=$WAIT" "$@" </dev/null; }

# Puts the package in for everyone; apt reads it with an account of its own, which may not look into a home. The password
# comes first, as a download would be for nothing without it.
package() {
    brought=$(mktemp -d "$temp/$APP.$me.XXXXXX") || return 1
    room "$brought" "$PACKAGE_ROOM"
    admin true || return 1
    fetch "$PACKAGE" "$PACKAGE_SUM" "$PACKAGE_SIZE" "$brought"
    chmod -R a+rX "$brought"
    say "$t_everyone"
    apt install -y "$brought/$PACKAGE"
}

# The part of `install.sh` that lets one run work at a time and brings back what a stopped one left (ADR-0112). At every
# moment a whole copy stands in its place, or waits in the work folder until this puts it back.

# Prints when the process $1 started, by the kernel's clock; nothing once it has ended.
born() {
    { read -r facts <"/proc/$1/stat"; } 2>/dev/null || return 0
    # After the name, which may hold anything, come the state and, as the 20th word, the start.
    # shellcheck disable=SC2086
    set -- ${facts##*)}
    [ "$1" = Z ] || say "${20}"
}

# True when $1 is a run's name, which nothing else has: `run.`, its process, a dash, and when that started.
named() {
    case ${1#run.} in
    "$1" | *[!0-9-]* | *-*-* | -* | *-) return 1 ;;
    *-*) ;;
    *) return 1 ;;
    esac
}

# True while the run $1 goes on: its process and the start of that, as another one may have the number later.
runs() {
    named "$1" || return 1
    id=${1#run.}
    [ "${id#*-}" = "$(born "${id%-*}")" ]
}

# True while another run that goes on has its name in the work folder.
others() {
    for run in "$lock"/run.*; do
        [ "$run" = "$mine" ] || ! runs "${run##*/}" || return 0
    done
    return 1
}

# Ends a run that could not write into the folder $1: the nearest folder that is there is named when it takes nothing from
# this account, and else it was chance and the same command may work.
closed() {
    near=$1
    while [ ! -e "$near" ] && [ ! -L "$near" ]; do near=${near%/*} near=${near:-/}; done
    [ ! -d "$near" ] || [ ! -w "$near" ] || [ ! -x "$near" ] || exit 1
    stop 25 "$t_closed" "  $near"
}

# Tries to take the work folder, in which a file names the run that has it. An ended run gives way: this one's name goes in
# first and then it looks for others, so of two that come at once the later one always sees the other. `unmade` tells that
# there is no folder and none could be made.
turn() {
    unmade=''
    if [ ! -e "$lock" ]; then
        # It comes with its name in it, so no other run ever sees it without.
        if { mkdir -p "$opt" && mkdir "$lock.$me" && true >"$lock.$me/$me"; } 2>/dev/null; then
            mv -T "$lock.$me" "$lock" 2>/dev/null || :
        else
            unmade=yes
        fi
        rm -rf "$lock.$me"
    fi
    for run in "$lock"/run.*; do
        # A living one's name is never changed, and an ended one's only one run can change; a folder may also have none.
        if [ "$run" = "$lock/run.*" ]; then
            { true >"$mine"; } 2>/dev/null || :
        elif ! runs "${run##*/}"; then
            mv -T "$run" "$mine" 2>/dev/null || :
        fi
    done
    ! others || stop 24 "$t_busy"
    [ -e "$mine" ]
}

# Deletes each folder that a run which has ended left at $1.<run>, with anything after a dot.
ended() {
    for dir in "$1".run.*; do
        run=${dir#"$1".run.}
        run=run.${run%%.*}
        if [ -d "$dir" ] && [ ! -L "$dir" ] && named "$run" && ! runs "$run"; then rm -rf "$dir" 2>/dev/null || :; fi
    done
}

# Deletes $1. What resists, such as a file that a disk on the network keeps for a running program, goes into the work
# folder.
gone() {
    rm -rf "$1" 2>/dev/null || [ ! -e "$1" ] || {
        [ -n "$work" ] && rest=$(mktemp -d "$work/rest.XXXXXX") && mv -T "$1" "$rest"
    }
}

# Empties the work folder but for its name. What resisted waits there for a later run.
empty() {
    for item in "$work"/*; do
        case $item in
        "$mine") ;;
        "$work"/rest.*) rm -rf "$item" 2>/dev/null || : ;;
        *) gone "$item" || return 1 ;;
        esac
    done
}

# Puts the old copy back when the new one never took its place.
back() {
    [ -e "$work/old" ] && [ -e "$work/$APP" ] || return 0
    gone "$root" && mv -T "$work/old" "$root"
}

# Takes what only the old copy showed out of the menu, once the new one has its place.
tidy() {
    [ -e "$work/old" ] || return 0
    list=$(shared "$work/old") && hide "$list" "$root"
}

# Begins a run: alone, and with what a stopped one left brought to its end. Where no work folder can be made there is
# nothing to guard either, and the rest goes on without.
begin() {
    lock=$opt/.$APP
    me=run.$$-$(born "$$")
    mine=$lock/$me
    # Another run may clear the folder at that very moment, so there is a second try.
    if turn || turn; then
        work=$lock
    elif [ -z "$unmade" ]; then
        closed "$lock"
    fi
    ended "$opt/.$APP"
    ended "$temp/$APP"
    [ -z "$work" ] || { back && { tidy || :; } && { empty || :; }; }
}

# Gives the work folder back, its name last: with anything left in it, it stays that of a run that has ended. Without this
# run's name it may already be another one's.
release() {
    if [ -e "$mine" ]; then
        tidy && empty && [ "$(say "$work"/*)" = "$mine" ] && rm -f "$mine" || return 1
    fi
    rmdir "$work" 2>/dev/null
}

# Runs at every end. A new copy that never took its place leaves nothing, and the old one comes back or waits.
leave() {
    code=$?
    set +e
    trap '' HUP INT TERM
    trap - EXIT
    if [ "$code" != 0 ] && [ -z "$told" ]; then
        code=1
        say "$t_failed" >&2
    fi
    # The end may have come while it took the work folder, which then is its own only if no other run is in it. Its name
    # is looked for last, as another run may have cleared it.
    if [ -z "$work" ] && [ -n "$mine" ]; then
        if others; then rm -f "$mine"; elif [ -e "$mine" ]; then work=$lock; fi
    fi
    # A step may fail by chance, so each gets a second try.
    [ -z "$me" ] || rm -rf "$lock.$me" "$temp/$APP.$me".* || rm -rf "$lock.$me" "$temp/$APP.$me".*
    if [ -n "$work" ]; then
        if back || back; then release || release; else say "$t_aside" "  $work/old" >&2; fi
        (cd "$HOME" && rmdir -p "${ROOT%/*}") 2>/dev/null
    fi
    # The terminal shows its lines as before.
    [ -z "$right" ] || printf '\033[?2501l'
    exit "$code"
}

# The part of `install.sh` that brings a file over HTTPS (ADR-0112), and first looks for the room it needs.

# Stops unless the folder $1 has $2 KiB free; one that does not tell counts as enough.
room() {
    free=$(df -Pk "$1" | sed -n '2s/.* \([0-9][0-9]*\)  *[0-9][0-9]*% .*/\1/p')
    [ -z "$free" ] || [ "$free" -ge "$2" ] || stop 15 "$t_space" "  $(($2 / 1024 + 1)) $t_mb"
}

# True when curl can bring a file: one from a snap may write to none of our folders.
curls() {
    case $(command -v curl || :) in
    '' | */snap/*) return 1 ;;
    esac
}

# Has wget bring what is missing of the file $1, over HTTPS alone. The new wget has a word for that and another for its
# bar; the old one sends plain HTTP to a port of this PC where nobody listens.
by_wget() {
    if wget --show-progress --version >/dev/null 2>&1; then
        http_proxy=http://127.0.0.1:9 no_proxy='' \
            wget --quiet --show-progress --continue --tries=1 --timeout="$STALL" --output-document="$1" "$ADDRESS$1"
    else
        wget --quiet --force-progress --https-enforce=hard --continue --tries=1 --timeout="$STALL" \
            --output-document="$1" "$ADDRESS$1"
    fi
}

# Brings what is missing of the file $1 into the folder $3, and is true once $2 bytes are there: the new wget ends well
# with half a file too. Every address is HTTPS, a redirect's too, and a download that stands still ends.
load() {
    if curls; then
        # It ends with 33 at a server that sends no parts: what is there goes, so the next try brings the file whole.
        curl --proto '=https' --fail --location --connect-timeout "$STALL" --speed-limit 1 --speed-time "$STALL" \
            --progress-bar --continue-at - --output "$3/$1" "$ADDRESS$1" || [ $? != 33 ] || rm -f "$3/$1"
    else
        # From inside, so its bar shows no long path.
        (cd "$3" && by_wget "$1")
    fi || :
    size=$({ wc -c <"$3/$1"; } 2>/dev/null) || size=0
    [ "$size" -ge "$2" ]
}

# True when the SHA-256 of the file $1 is $2.
ours() {
    sum=$(sha256sum <"$1") || exit 1
    [ "${sum%% *}" = "$2" ]
}

# Brings the file $1 into the folder $4 and stops unless its SHA-256 is $2; it has $3 bytes. A download that is cut goes
# on where it stopped, a few times. Parts that do not fit, as the new wget joins them from a server that began anew, go,
# and it comes whole once more.
fetch() {
    say "$t_download"
    try=1
    until load "$1" "$3" "$4"; do
        [ "$try" -lt "$TRIES" ] || stop 20 "$t_no_download"
        try=$((try + 1))
        say "$t_retry"
        sleep "$PAUSE" || :
    done
    if [ "$try" -gt 1 ] && ! ours "$4/$1" "$2"; then
        rm -f "$4/$1"
        load "$1" "$3" "$4" || stop 20 "$t_no_download"
    fi
    ours "$4/$1" "$2" || stop 21 "$t_wrong_file"
}

# The part of `install.sh` for the person's own folder (ADR-0112): the program's folder, the menu, the command, and the
# start at sign-in. It never needs an administrator.

# The files that desktops read in the copy at $1, by their paths under its share folder. A half-removed one may have none.
shared() { [ ! -d "$1/$SHARE" ] || (cd "$1/$SHARE" && find . -type f); }

# The text $1 as a menu entry holds it, and the program $1 as an entry's command names it: as `written.rs` writes both.
value() { printf '%s\n' "$1" | sed 's/\\/\\\\/g'; }
quoted() { printf '%s\n' "$1" | sed 's/["`$\\]/\\&/g; s/%/%%/g; s/\\/\\\\/g'; }

# Finds the program by the path the system shows for it, whatever links lead there; its folder need not be there yet.
# `tried` and `called` are how a menu entry names it.
find_program() {
    real=$(cd "$opt" 2>/dev/null && pwd -P) || real=$(cd "$HOME" && pwd -P)/${ROOT%/*}
    program=$real/$APP/bin/$APP
    tried=TryExec=$(value "$program")
    called=$(quoted "$program")
}

# Writes the menu entry $1 with the program's whole path, which every desktop finds, and hides once it is gone.
entry() {
    while IFS= read -r line; do
        case $line in
        "Exec=$APP"*) printf '%s\nExec="%s"%s\n' "$tried" "$called" "${line#"Exec=$APP"}" ;;
        *) printf '%s\n' "$line" ;;
        esac
    done <"$1"
}

# Makes the folder $1 if it is missing, and ends the run when nothing can be put into it.
ready() { { mkdir -p "$1" && [ -w "$1" ]; } 2>/dev/null || closed "$1"; }

# Takes away what lies at $1, a menu file's place, as another account's file takes no text from this one. The run ends when
# it stays and is no file to write into.
vacate() {
    rm -f "$1" 2>/dev/null || [ ! -e "$1" ] || { [ -f "$1" ] && [ -w "$1" ]; } || stop 25 "$t_taken" "  $1"
}

# Shows the copy at $1 in the applications menu, and makes the program a command unless one has that name already.
show() {
    list=$(shared "$1")
    while IFS= read -r file; do
        file=${file#./}
        ready "$data/${file%/*}"
        vacate "$data/$file"
        case $file in
        *.desktop) entry "$1/$SHARE/$file" >"$data/$file" ;;
        *) cp "$1/$SHARE/$file" "$data/$file" ;;
        esac
    done <<END
$list
END
    ready "$data/$ICONS"
    touch "$data/$ICONS"
    if [ ! -e "$link" ] && [ ! -L "$link" ]; then
        ready "${link%/*}"
        ln -s "$root/bin/$APP" "$link"
    fi
}

# Takes the files $1 out of the menu, but not one that the copy at $2, if any, has too; false when one stays.
hide() {
    kept=''
    while IFS= read -r file; do
        [ -n "$file" ] || continue
        [ -z "${2:-}" ] || [ ! -e "$2/$SHARE/$file" ] || continue
        rm -f "$data/$file" 2>/dev/null || kept=yes
        (cd "$data" && rmdir -p "${file%/*}") 2>/dev/null || :
    done <<END
$1
END
    [ -z "$kept" ]
}

# Puts the new copy in the old one's place, once both are on the disk whole. The old files are deleted where they lie, so
# a copy that still runs goes on, and the next start knows a stuck one by its path.
swap() {
    if [ -e "$root" ]; then
        # A second name for each file, or a copy on a disk that has no such names.
        if ! cp -al "$root" "$work/half" 2>/dev/null; then
            rm -rf "$work/half"
            cp -a "$root" "$work/half"
        fi
        mv -T "$work/half" "$work/old"
    fi
    sync -f "$work"
    gone "$root"
    mv -T "$work/$APP" "$root"
}

# Puts KeyXtend into the person's own folder.
folder() {
    [ "$who" != 0 ] || stop 16 "$t_root"
    ! packaged || stop 17 "$t_packaged"
    need tar 13
    need xz 13
    if [ -z "$work" ]; then
        room "$HOME" "$FOLDER_ROOM"
        closed "$opt"
    fi
    empty
    room "$work" "$FOLDER_ROOM"
    fetch "$FOLDER" "$FOLDER_SUM" "$FOLDER_SIZE" "$work"
    say "$t_own"
    # From inside, as `tar` reads a backslash or a colon in a path its own way. Each file takes today's time, or it
    # would warn about all of them on a PC whose clock is behind.
    (cd "$work" && tar -xmJf "$FOLDER")
    swap
    show "$root"
    sync -f "$root" "$data"
}

# The libraries this system lacks, each by its name without the version, as most systems name its package.
missing() {
    for file in "$root/bin/$APP"* "$root/plugins"/*/*.so; do
        LC_ALL=C ldd "$file" 2>/dev/null || :
    done | sed -n 's/^[[:space:]]*\([^ ]*\)\.so[^ ]* => not found$/  \1/p' | sort -u
}

# True while the command is the folder's.
linked() {
    case $(readlink "$link" || :) in
    "$root/bin/$APP" | "$program") ;;
    *) return 1 ;;
    esac
}

# True while the start at sign-in is the folder's. On a change to the package ($1) one that is turned off counts as the
# person's, as it turns the package's off too.
starts() {
    grep -Fqx "$tried" "$start" 2>/dev/null || return 1
    [ -n "$1" ] || return 0
    off=0
    grep -Eq "$OFF" "$start" || off=$?
    [ "$off" = 1 ]
}

# Takes the folder's copy away but the person's data, each step by itself. A copy that runs goes on, and `rest` names what
# stays, so the tools' own lines are left out.
away() {
    hide "$list" || :
    ! linked || rm -f "$link" || :
    ! starts "$1" || rm -f "$start" || :
    gone "$root" || :
    [ -z "$work" ] || empty || :
    # The folders in the home that are empty now go too.
    rmdir "$data" || :
    (cd "$HOME" && rmdir -p "${ROOT%/*}" "$COMMANDS") || :
} 2>/dev/null

# Prints the path of each thing that is still there of it, one a line; for a removal ($1 is empty) also of what the work
# folder still holds.
rest() {
    while IFS= read -r file; do
        [ -z "$file" ] || [ ! -e "$data/$file" ] || say "  $data/${file#./}"
    done <<END
$list
END
    ! linked || say "  $link"
    ! starts "$1" || say "  $start"
    [ ! -e "$root" ] || say "  $root"
    [ -n "$1" ] || [ -z "$work" ] || for item in "$work"/rest.*; do
        [ ! -e "$item" ] || say "  $item"
    done
}

# Ends the copies that run from the folder, or from what was left of an older one.
finish() {
    ends '' "$real/$APP" "$real/.$APP"
}

# Takes the folder's copy away for good with the copies that run, and again while one of them holds a file. Each step
# comes twice at least, so one that failed by chance does no harm.
clear() {
    tries=$HOLD
    away ''
    finish
    while :; do
        away ''
        finish
        left=$(rest '')
        if [ -z "$left" ] || [ "$tries" = 0 ]; then return; fi
        tries=$((tries - 1))
        sleep 1 || :
    done
}

# Ends each program that runs from one of the folders after $1 and whose path the system shows with $1 at its end. The
# package's removal and the one command's both run this (ADR-0112).
ends() {
    end=$1
    shift
    for exe in /proc/[0-9]*/exe; do
        # Another account's program tells nothing.
        [ -e "$exe" ] || continue
        path=$(readlink "$exe" 2>/dev/null || true)
        id=${exe#/proc/}
        for folder; do
            case $path in "$folder"/*"$end") kill "${id%/exe}" 2>/dev/null || true ;; esac
        done
    done
}

# Tells that it is in, how to take it away again ($1), and last where to start it, as this never starts it. $2 names what
# the system lacks.
tell() {
    say "$t_installed"
    [ -z "$have" ] || say "$t_updated"
    [ -z "$moved" ] || say "$t_changed"
    [ -z "$left" ] || say "$t_left" "$left"
    [ -z "$2" ] || say "$t_lacks" "$2"
    say "$t_later" "$1" "$t_open"
}

# Takes the folder's copy away once the package is in.
change() {
    [ -e "$root" ] || return 0
    list=$(shared "$root")
    # Twice, so a step that failed by chance does no harm.
    away change
    away change
    left=$(rest change)
    have='' moved=yes
}

# Takes the way that fits: the package where apt and an administrator are, else the person's own folder ($1: only that).
install() {
    begin || exit 1
    find_program
    [ -n "$FOLDER_SUM" ] || stop 3 "$t_kept" "  $WEBSITE"
    suits
    left='' moved=''
    have=$(version)
    [ -z "$have" ] || at_least "$VERSION" "$have" || stop 19 "$t_newer"
    if [ -z "${1:-}" ] && fits; then
        if package; then
            change
            tell "$(typed "apt remove $APP")" ''
            return
        fi
        ! packaged || stop 22 "$t_half"
        say "$t_refused"
        rm -rf "$brought" || :
    elif [ -z "${1:-}" ] && packaged; then
        stop 22 "$t_update" '  su -'
    fi
    folder
    again=$(printf '%s\n' "$root/$KEPT" | sed "s/'/'\\\\''/g; s/.*/'&'/")
    tell "  sh $again --remove" "$(missing)"
}

# Takes the mouse rule of the app's own setup away with the rights it gave, or says how.
unrule() {
    admin sh -s <<'END' && return
rm -f '/etc/udev/rules.d/70-keyxtend-input.rules' || exit 1
# The mouse rule stops counting (ADR-0100), as the administrator, once its file is gone: a removal of the package and
# the one command's both run this.
apply() {
{ /usr/sbin/modprobe -q uinput 2>/dev/null || :; } &&
/usr/bin/udevadm control --reload &&
/usr/bin/udevadm trigger --action=bind --subsystem-match=misc --sysname-match=uinput &&
/usr/bin/udevadm trigger --action=bind --subsystem-match=input --sysname-match='event*' --property-match=ID_INPUT_MOUSE=1 &&
{ /usr/bin/udevadm settle --timeout=10 || :; }
}
if [ -e /run/udev/control ]; then
    # udev gives a device its old rights once more at the event that follows the rule's end, and Ubuntu 22.04's at every
    # one, so they are taken after it. A device keeps them where another rule gives them at that event too; what a rule
    # for other events alone gave comes back when the device is plugged in again or the PC restarts.
    apply || echo "KeyXtend: the mouse rule counts until the next restart" >&2
    for path in /dev/uinput $(udevadm trigger --dry-run --verbose --tag-match=keyxtend 2>/dev/null || true); do
        facts=$(udevadm info --query=property "$path" 2>/dev/null || true)
        printf '%s\n' "$facts" | grep -q '^CURRENT_TAGS=.*:uaccess:' ||
            setfacl -b "$(printf '%s\n' "$facts" | sed -n 's/^DEVNAME=//p')" 2>/dev/null || true
    done
fi
END
    [ ! -e "$RULE" ] || say "$t_rule" "$(typed "rm $RULE")"
}

# Removes whichever way it came in. The running copy ends last, as the password may be typed with it.
remove() {
    # A disk on the network keeps a file while it is open, so the copy in the folder is read whole and let go first.
    case $0 in
    */"$KEPT") text=$(cat "$0") && exec sh -c "$text" "$APP" --remove ;;
    esac
    begin || exit 1
    find_program
    list=$(shared "$root")
    if ! packaged && [ ! -e "$root" ]; then
        finish
        stop 18 "$t_none"
    fi
    say "$t_removing"
    [ ! -e "$RULE" ] || unrule
    if packaged; then
        apt remove -y "$APP" || ! packaged || stop 22 "$t_admin" "$(typed "apt remove $APP")"
    fi
    clear
    [ -n "$left" ] || say "$t_removed"
    [ ! -d "$data/$DATA" ] || say "$t_data" "  $data/$DATA"
    [ -z "$left" ] || stop 25 "$t_left" "$left"
}

# Reads the one word a person may give: $1 says how many came, and $2 is the first.
main() {
    trap leave EXIT
    trap 'exit 130' HUP INT TERM
    speak
    places
    case $1$2 in
    0) install ;;
    1--folder) install own ;;
    1--remove) remove ;;
    *) stop 2 "$t_usage" '  --folder' '  --remove' ;;
    esac
}

main "$#" "${1:-}"
# end
