# Use a dedicated per-user desktop notification identity and protocol-only activation.
$ErrorActionPreference = 'Stop'
$id = 'ThomasPeire.peerctx'
$tag = 'context'
$group = 'sync'
$manager = [Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType=WindowsRuntime]
if ($env:PEERCTX_TOAST_MODE -eq 'clear') {
    $manager::History.Remove($tag, $group, $id)
    return
}

$exe = $env:PEERCTX_RESOLVER_EXE
$hostExe = Join-Path ([Environment]::SystemDirectory) 'wscript.exe'
$launcher = Join-Path $env:LOCALAPPDATA 'peerctx\review-conflict.js'
$arguments = '//NoLogo //E:JScript "{0}" "{1}"' -f $launcher, $exe
# The protocol supplies no file, arguments, or decision to the CLI.
$source = @'
var shell = new ActiveXObject("WScript.Shell");
shell.Environment("Process").Item("PEERCTX_RESOLVER_EXE") = WScript.Arguments.Item(0);
if (shell.Run('"%PEERCTX_RESOLVER_EXE%" resolve', 0, true) !== 0) {
    shell.Popup("Could not finish the review. Run peerctx resolve for details.", 0, "peerctx", 48);
}
'@
$classes = [Microsoft.Win32.Registry]::CurrentUser
$key = 'Software\Classes\peerctx-resolve'
$owner = $classes.OpenSubKey($key)
try {
    if ($owner -and $owner.GetValue('PeerctxOwner') -ne $id) { throw 'Another application owns the peerctx-resolve protocol.' }
} finally { if ($owner) { $owner.Dispose() } }
$shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'peerctx conflict review.lnk'
$link = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut)
$description = 'Review shared context with peerctx'
if ([IO.File]::Exists($shortcut) -and $link.Description -ne $description) { throw "A different shortcut exists at $shortcut." }
if ([IO.File]::Exists($launcher) -and [IO.File]::ReadAllText($launcher).Replace("`r`n","`n") -cne $source.Replace("`r`n","`n")) {
    throw "A different launcher exists at $launcher."
}
if ($env:PEERCTX_TOAST_MODE -eq 'unregister') {
    $classes.DeleteSubKeyTree($key, $false)
    [IO.File]::Delete($shortcut)
    [IO.File]::Delete($launcher)
    return
}
[IO.File]::WriteAllText($launcher, $source)
$protocol = $classes.CreateSubKey($key)
try {
    $protocol.SetValue('PeerctxOwner', $id)
    $protocol.SetValue('', 'URL:peerctx conflict review')
    $protocol.SetValue('URL Protocol', '')
    $command = $protocol.CreateSubKey('shell\open\command')
    try { $command.SetValue('', ('"{0}" {1}' -f $hostExe, $arguments)) } finally { $command.Dispose() }
} finally { $protocol.Dispose() }

# A desktop shortcut with an AUMID and a stub activator lets protocol toasts
# stay actionable in Notification Center after the sender has exited.
$link.TargetPath = $hostExe
$link.Arguments = $arguments
$link.Description = $description
$link.IconLocation = "$exe,0"
$link.Save()
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class PeerctxShortcut {
    [StructLayout(LayoutKind.Sequential, Pack=4)]
    struct Key { public Guid fmtid; public uint pid; }
    [StructLayout(LayoutKind.Sequential)]
    struct Variant { public ushort type, reserved1, reserved2, reserved3; public IntPtr value, padding; }
    [ComImport, InterfaceType(ComInterfaceType.InterfaceIsIUnknown), Guid("886d8eeb-8cf2-4446-8d02-cdba1dbdcf99")]
    interface Store {
        void GetCount(out uint count);
        void GetAt(uint index, out Key key);
        void GetValue(ref Key key, out Variant value);
        void SetValue(ref Key key, ref Variant value);
        void Commit();
    }
    [DllImport("shell32.dll", CharSet=CharSet.Unicode, PreserveSig=false)]
    static extern void SHGetPropertyStoreFromParsingName(string path, IntPtr context, uint flags,
        ref Guid iid, [MarshalAs(UnmanagedType.Interface)] out Store store);
    public static void Register(string path, string id) {
        Guid iid = typeof(Store).GUID;
        Store store;
        SHGetPropertyStoreFromParsingName(path, IntPtr.Zero, 2, ref iid, out store);
        var key = new Key { fmtid = new Guid("9f4c2855-9f79-4b39-a8d0-e1d42de1d5f3"), pid = 5 };
        var name = new Variant { type = 31, value = Marshal.StringToCoTaskMemUni(id) };
        var clsid = new Variant { type = 72, value = Marshal.AllocCoTaskMem(16) };
        try {
            Marshal.Copy(new Guid("285AF00F-114E-480D-894B-8537A7A11380").ToByteArray(), 0, clsid.value, 16);
            store.SetValue(ref key, ref name);
            key.pid = 26;
            store.SetValue(ref key, ref clsid);
            store.Commit();
        } finally {
            Marshal.ReleaseComObject(store);
            Marshal.FreeCoTaskMem(name.value);
            Marshal.FreeCoTaskMem(clsid.value);
        }
    }
}
'@
[PeerctxShortcut]::Register($shortcut, $id)
$xml = [Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType=WindowsRuntime]::new()
$xml.LoadXml(@'
<toast activationType="protocol" launch="peerctx-resolve:review">
  <visual><binding template="ToastGeneric">
    <text>Shared context needs review</text>
    <text>This device and the shared repository both have new commits.</text>
  </binding></visual>
  <actions><action content="View conflict" activationType="protocol" arguments="peerctx-resolve:review"/></actions>
</toast>
'@)
$toast = [Windows.UI.Notifications.ToastNotification, Windows.UI.Notifications, ContentType=WindowsRuntime]::new($xml)
$toast.Tag = $tag
$toast.Group = $group
$notifier = $manager::CreateToastNotifier($id)
if ($notifier.Setting -ne 'Enabled') { throw "Windows notifications for peerctx are disabled ($($notifier.Setting)). Check notification settings." }
$notifier.Show($toast)
