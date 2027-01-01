set -eu
kit=$(packaging/android/kit.sh scramble-ui)
python3 - "$kit" <<'P'
import sys
k=sys.argv[1]
def sub(f,prs):
    s=open(f).read()
    for a,b in prs:
        assert a in s,a
        s=s.replace(a,b,1)
    open(f,'w').write(s)
L='android.util.Log.i("kbd", '
sub(k+'/android/kotlin/tools/scramble/ui/Keyboard.kt',[
('        private fun told(done: Boolean): Boolean {\n','        private fun told(done: Boolean): Boolean {\n            '+L+'"told $number batches $batches text [$editable] view ${System.identityHashCode(this)}")\n'),
('            val down = event.action == KeyEvent.ACTION_DOWN\n','            '+L+'"sendKeyEvent $number $event")\n            val down = event.action == KeyEvent.ACTION_DOWN\n'),
('        val shortcut =','        '+L+'"preIme $event")\n        val shortcut ='),
('    override fun run() = later()','    override fun run() = later()\n    override fun dispatchKeyEvent(event: KeyEvent): Boolean { '+L+'"dispatch $event"); return super.dispatchKeyEvent(event) }'),
('.also { it.number = started(info, it.editable) }','.also { it.number = started(info, it.editable); '+L+'"started ${it.number} [${it.editable}]") }'),
])
sub(k+'/src/mobile/android/keyboard.rs',[
('        let mut now = lock(&TYPED);\n        let (current, Some(typed)) =','        let mut now = lock(&TYPED);\n        eprintln!("kbd typed {number} now {} some {} [{words}]", now.0, now.1.is_some());\n        let (current, Some(typed)) ='),
('    if !presses.is_empty() {','    eprintln!("kbd presses {}", presses.len());\n    if !presses.is_empty() {'),
])
P
rm -rf target/*/release/.fingerprint/scramble-ui-*
