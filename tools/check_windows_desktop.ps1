# Exercise the package example through the native Windows accessibility bridge.
# Only the child fixture receives UI Automation actions. No desktop keystrokes.
[CmdletBinding()]
param([string]$Example = "$PSScriptRoot/../target/debug/examples/accessibility.exe")
$ErrorActionPreference = 'Stop'
$exe = (Resolve-Path -LiteralPath $Example).Path
if ([IO.Path]::GetFileName($exe) -ne 'accessibility.exe') {
    throw 'Expected the accessibility.exe example'
}

$observer = Start-Job -ArgumentList $exe, $PID -ScriptBlock {
    param($exe, $parent)
    $ErrorActionPreference = 'Stop'
    Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
    $descendants = [System.Windows.Automation.TreeScope]::Descendants

    function Wait-DocumentState([string]$description, [scriptblock]$probe) {
        $until = [DateTime]::UtcNow.AddSeconds(12)
        do {
            Start-Sleep -Milliseconds 100
            $value = & $probe
            if ($value) { return $value }
        } while ([DateTime]::UtcNow -lt $until)
        throw "Timed out waiting for $description"
    }

    function Get-DocumentControl([string]$id) {
        $property = [System.Windows.Automation.AutomationElement]::AutomationIdProperty
        $condition = [System.Windows.Automation.PropertyCondition]::new($property, $id)
        $window.FindFirst($descendants, $condition)
    }

    $childId = Wait-DocumentState 'the example process' {
        Get-CimInstance Win32_Process -Filter "Name='accessibility.exe' AND ParentProcessId=$parent" |
            Where-Object { $_.ExecutablePath -eq $exe } |
            Select-Object -First 1 -ExpandProperty ProcessId
    }
    $fixture = Get-Process -Id $childId
    try {
        $window = Wait-DocumentState 'the settings window' {
            $fixture.Refresh()
            if ($fixture.MainWindowHandle -ne [IntPtr]::Zero) {
                [System.Windows.Automation.AutomationElement]::FromHandle($fixture.MainWindowHandle)
            }
        }
        $button = Wait-DocumentState 'document-save' { Get-DocumentControl 'document-save' }
        $save = $button.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern)
        $save.Invoke()
        $null = Wait-DocumentState 'invalid field focus' {
            (Get-DocumentControl 'document-name').Current.HasKeyboardFocus
        }
        $edit = (Get-DocumentControl 'document-name').GetCurrentPattern(
            [System.Windows.Automation.ValuePattern]::Pattern)
        $edit.SetValue('库存🙂')
        $null = Wait-DocumentState 'Unicode field value' { $edit.Current.Value -eq '库存🙂' }

        $switch = (Get-DocumentControl 'document-notify').GetCurrentPattern(
            [System.Windows.Automation.TogglePattern]::Pattern)
        if ($switch.Current.ToggleState -ne 'On') { throw 'Expected notifications on' }
        $switch.Toggle()
        $null = Wait-DocumentState 'toggle off' { $switch.Current.ToggleState -eq 'Off' }

        $menu = (Get-DocumentControl 'document-format').GetCurrentPattern(
            [System.Windows.Automation.ExpandCollapsePattern]::Pattern)
        $menu.Expand()
        $null = Wait-DocumentState 'expanded list' { $menu.Current.ExpandCollapseState -eq 'Expanded' }
        $menu.Collapse()
        $null = Wait-DocumentState 'collapsed list' { $menu.Current.ExpandCollapseState -eq 'Collapsed' }
        $save.Invoke()
        $null = Wait-DocumentState 'a single successful save' {
            $names = $window.FindAll($descendants, [System.Windows.Automation.Condition]::TrueCondition) |
                ForEach-Object { $_.Current.Name }
            $names -contains 'Saved · 1 · 库存🙂 · PNG'
        }
        'Windows UI Automation passed: focus, Unicode value, toggle, expand/collapse, save count.'
    }
    finally {
        if (!$fixture.HasExited) {
            [void]$fixture.CloseMainWindow()
            if (!$fixture.WaitForExit(5000)) {
                $fixture.Kill()
                throw 'The example failed to close normally'
            }
        }
        $fixture.Dispose()
    }
}

try {
    & $exe --english --contrast
    Receive-Job -Job $observer -Wait
    if ($LASTEXITCODE -ne 0) { throw "Example exited with code $LASTEXITCODE" }
}
finally {
    Remove-Job -Job $observer -Force
}
