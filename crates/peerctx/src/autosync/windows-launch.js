// WScript is a GUI host. Start the console CLI hidden and pass its result to Task Scheduler.
try {
    var shell = new ActiveXObject("WScript.Shell");
    var env = shell.Environment("Process");
    // Run expands environment variables. Expand the placeholder once so a literal
    // percent sign in the executable path is preserved.
    env.Item("PEERCTX_AUTOSYNC_EXE") = WScript.Arguments.Item(0);
    WScript.Quit(shell.Run('"%PEERCTX_AUTOSYNC_EXE%" autosync run', 0, true));
} catch (error) {
    WScript.Quit(1);
}
