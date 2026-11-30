[CmdletBinding()]
param([string]$VerifyWith)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.dll, System.Windows.Forms.dll, System.Drawing.dll -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Windows.Forms;
using System.Drawing;

public sealed class VariationDemoForm : Form
{
    [DllImport("user32.dll")]
    public static extern bool SetProcessDpiAwarenessContext(IntPtr context);

    protected override void WndProc(ref Message message)
    {
        // CmsDesk posts bound-window clicks to the form's HWND.
        // Manual clicks on controls follow the regular WinForms path.
        if (message.Msg == 0x0202)
        {
            long point = message.LParam.ToInt64();
            Button button = GetChildAtPoint(new Point((short)point, (short)(point >> 16))) as Button;
            if (button != null)
            {
                button.PerformClick();
                return;
            }
        }
        base.WndProc(ref message);
    }
}
'@

[void][VariationDemoForm]::SetProcessDpiAwarenessContext([IntPtr](-4))
[System.Windows.Forms.Application]::EnableVisualStyles()

$form = [VariationDemoForm]::new()
$form.Text = 'CmsDesk Variation Demo'
$form.AutoScaleMode = 'None'
$form.ClientSize = [Drawing.Size]::new(280, 190)
$form.FormBorderStyle = 'FixedDialog'
$form.MaximizeBox = $false
$form.StartPosition = 'CenterScreen'

function Add-DemoButton([string]$Caption, [int]$Left, [int]$Top) {
    $button = [Windows.Forms.Button]::new()
    $button.Text = $Caption
    $button.SetBounds($Left, $Top, 100, 36)
    $form.Controls.Add($button)
    return $button
}

$stepA = Add-DemoButton 'Step A' 20 37
$stepB = Add-DemoButton 'Step B' 160 37
$save = Add-DemoButton 'Save' 20 97
$reset = Add-DemoButton 'Reset' 160 97
$status = [Windows.Forms.Label]::new()
$status.SetBounds(20, 151, 245, 25)
$form.Controls.Add($status)
$steps = [Collections.Generic.List[string]]::new()

function Reset-Demo {
    $steps.Clear()
    $stepA.Enabled = $true
    $stepB.Enabled = $true
    $save.Enabled = $false
    $status.Text = 'Ready'
}

function Complete-DemoStep($Button, [string]$Step) {
    $Button.Enabled = $false
    $steps.Add($Step)
    $status.Text = $steps -join ' > '
    $save.Enabled = $steps.Count -eq 2
}

$stepA.Add_Click({ Complete-DemoStep $stepA 'A' })
$stepB.Add_Click({ Complete-DemoStep $stepB 'B' })
$save.Add_Click({
    $save.Enabled = $false
    $status.Text = ($steps -join ' > ') + ' > Saved'
})
$reset.Add_Click({ Reset-Demo })
Reset-Demo

function Invoke-DemoWorker([string]$Executable, [string]$AppData, [bool]$Check) {
    $scriptPath = Join-Path $PSScriptRoot 'demo.cms'
    $utf8 = [Text.UTF8Encoding]::new($false)
    $source = $utf8.GetBytes([IO.File]::ReadAllText($scriptPath))
    $path = $utf8.GetBytes($scriptPath)
    $options = [int]$Check
    $header = $utf8.GetBytes("CMS2 $($source.Length) $($path.Length) 0 0 0 0 1 0 0 $options`n")

    $start = [Diagnostics.ProcessStartInfo]::new($Executable, '--worker ru')
    $start.UseShellExecute = $false
    $start.RedirectStandardInput = $true
    $start.RedirectStandardOutput = $true
    $start.StandardOutputEncoding = $utf8
    $start.EnvironmentVariables['LOCALAPPDATA'] = $AppData
    $worker = [Diagnostics.Process]::Start($start)
    try {
        $output = $worker.StandardOutput.ReadToEndAsync()
        $inputStream = $worker.StandardInput.BaseStream
        $inputStream.Write($header, 0, $header.Length)
        $inputStream.Write($path, 0, $path.Length)
        $inputStream.Write($source, 0, $source.Length)
        $inputStream.Flush()
        $time = [Diagnostics.Stopwatch]::StartNew()
        while (!$worker.HasExited -and $time.Elapsed.TotalSeconds -lt 5) {
            [Windows.Forms.Application]::DoEvents()
            Start-Sleep -Milliseconds 5
        }
        if (!$worker.HasExited) {
            $worker.Kill()
            $worker.WaitForExit()
            throw 'CmsDesk worker timed out.'
        }
        [Windows.Forms.Application]::DoEvents()
        return @{ ExitCode = $worker.ExitCode; Output = $output.GetAwaiter().GetResult() }
    }
    finally {
        $worker.Dispose()
    }
}

function Test-Demo([string]$Executable) {
    $tempRoot = [IO.Path]::GetFullPath([IO.Path]::GetTempPath())
    $appData = Join-Path $tempRoot ('cmsdesk-variation-' + [Guid]::NewGuid())
    $packageDir = Join-Path $appData 'CmsDesk/modules'
    New-Item -ItemType Directory -Path $packageDir -Force | Out-Null
    try {
        $missing = Invoke-DemoWorker $Executable $appData $true
        if ($missing.ExitCode -eq 0 -or $missing.Output -notmatch '(?m)^error\t.*v1') {
            throw "Expected an installation error for the missing module. $($missing.Output)"
        }
        Copy-Item -LiteralPath (Join-Path $PSScriptRoot '../variation.cms') -Destination $packageDir
        $form.ShowInTaskbar = $false
        $form.Show()
        $orders = [Collections.Generic.HashSet[string]]::new()
        for ($i = 0; $i -lt 20; $i++) {
            Reset-Demo
            $result = Invoke-DemoWorker $Executable $appData $false
            $log = $result.Output
            if ($result.ExitCode -ne 0 -or $log -notmatch '(?m)^log\t[^\r\n]+: ([AB]) → ([AB])\r?$') {
                throw "Scenario failed. $log"
            }
            $first = $Matches[1]
            $second = $Matches[2]
            $clicks = [regex]::Matches($log, '(?m)^log\t[^\r\n]+: ([AB]|Сохранить) \(\d+, \d+\), [^\r\n]+ (\d+) мс\r?$')
            $wait = [regex]::Match($log, '(?m)^log\tПауза: выбрано (\d+) мс\r?$')
            $elapsed = [regex]::Match($log, '(?m)^log\tПауза: прошло (\d+) мс\r?$')
            if ($status.Text -ne "$first > $second > Saved" -or $clicks.Count -ne 3 -or
                $clicks[0].Groups[1].Value -ne $first -or $clicks[1].Groups[1].Value -ne $second -or
                $clicks[2].Groups[1].Value -ne 'Сохранить' -or !$wait.Success -or !$elapsed.Success -or
                [int]$wait.Groups[1].Value -lt 200 -or [int]$wait.Groups[1].Value -gt 500 -or
                [int]$elapsed.Groups[1].Value -lt ([int]$wait.Groups[1].Value - 16)) {
                throw "Unexpected form state or journal. $($status.Text)`n$log"
            }
            [void]$orders.Add("$first > $second")
            if ($orders.Count -eq 2) {
                Write-Output "Verified both orders across $($i + 1) runs."
                Write-Output $log
                return
            }
        }
        throw 'Only one order was observed in 20 runs.'
    }
    finally {
        $resolvedAppData = (Resolve-Path -LiteralPath $appData).ProviderPath
        if ([IO.Path]::GetDirectoryName($resolvedAppData) -eq $tempRoot.TrimEnd('\')) {
            Remove-Item -LiteralPath $resolvedAppData -Recurse -Force
        }
    }
}

try {
    if ($VerifyWith) {
        Test-Demo (Resolve-Path -LiteralPath $VerifyWith).ProviderPath
    } else {
        [void]$form.ShowDialog()
    }
}
finally {
    $form.Dispose()
}
