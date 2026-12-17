# Draws the 1024x1024 Transfer app icon (app-icon.png): an indigo rounded square
# with a white arrow dropping into a tray. Regenerate sizes with `npm run tauri icon app-icon.png`.
param([string]$Out = "$PSScriptRoot\..\app-icon.png")
Add-Type -AssemblyName System.Drawing

$S = 1024
$bmp = New-Object System.Drawing.Bitmap $S, $S
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = 'AntiAlias'
$g.InterpolationMode = 'HighQualityBicubic'
$g.Clear([System.Drawing.Color]::Transparent)

function RoundRect([float]$x, [float]$y, [float]$w, [float]$h, [float]$r) {
  $p = New-Object System.Drawing.Drawing2D.GraphicsPath
  $p.AddArc($x, $y, 2*$r, 2*$r, 180, 90)
  $p.AddArc($x + $w - 2*$r, $y, 2*$r, 2*$r, 270, 90)
  $p.AddArc($x + $w - 2*$r, $y + $h - 2*$r, 2*$r, 2*$r, 0, 90)
  $p.AddArc($x, $y + $h - 2*$r, 2*$r, 2*$r, 90, 90)
  $p.CloseFigure()
  return $p
}

# Body: 824px squircle-ish rounded square, centred, with a diagonal indigo gradient.
$m = 100; $body = RoundRect $m $m ($S - 2*$m) ($S - 2*$m) 190
$rect = New-Object System.Drawing.RectangleF $m, $m, ($S - 2*$m), ($S - 2*$m)
$grad = New-Object System.Drawing.Drawing2D.LinearGradientBrush $rect, `
  ([System.Drawing.Color]::FromArgb(255, 130, 128, 246)), ([System.Drawing.Color]::FromArgb(255, 68, 66, 196)), 60
$g.FillPath($grad, $body)

# Soft top sheen.
$sheenRect = New-Object System.Drawing.RectangleF $m, $m, ($S - 2*$m), (($S - 2*$m) / 2)
$sheen = New-Object System.Drawing.Drawing2D.LinearGradientBrush $sheenRect, `
  ([System.Drawing.Color]::FromArgb(46, 255, 255, 255)), ([System.Drawing.Color]::FromArgb(0, 255, 255, 255)), 90
$g.SetClip($body); $g.FillRectangle($sheen, $sheenRect); $g.ResetClip()

# Glyph: arrow down into an open tray.
$white = New-Object System.Drawing.Pen ([System.Drawing.Color]::White), 64
$white.StartCap = 'Round'; $white.EndCap = 'Round'; $white.LineJoin = 'Round'
$cx = $S / 2
$g.DrawLine($white, $cx, 300, $cx, 590)                       # shaft
$g.DrawLines($white, [System.Drawing.PointF[]]@(
  (New-Object System.Drawing.PointF ($cx - 140), 460),
  (New-Object System.Drawing.PointF $cx, 600),
  (New-Object System.Drawing.PointF ($cx + 140), 460)))      # head
$g.DrawLines($white, [System.Drawing.PointF[]]@(
  (New-Object System.Drawing.PointF 300, 620),
  (New-Object System.Drawing.PointF 300, 724),
  (New-Object System.Drawing.PointF 724, 724),
  (New-Object System.Drawing.PointF 724, 620)))               # tray

$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
"wrote $Out"
