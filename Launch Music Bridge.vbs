Set s=CreateObject("WScript.Shell")
d=CreateObject("Scripting.FileSystemObject").GetParentFolderName(WScript.ScriptFullName)
s.CurrentDirectory=d
REM Runs the bridge with no console window. Needs Python 3 (pythonw) on PATH.
s.Run "pythonw """ & d & "\local-music-bridge.py""",0,False
