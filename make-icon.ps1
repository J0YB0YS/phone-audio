Add-Type -AssemblyName System.Drawing
$out = Join-Path $PSScriptRoot 'icons'
function RR($g, $brush, $x, $y, $w, $h, $r) {
  $p = New-Object System.Drawing.Drawing2D.GraphicsPath
  $p.AddArc($x, $y, $r*2, $r*2, 180, 90); $p.AddArc($x+$w-$r*2, $y, $r*2, $r*2, 270, 90)
  $p.AddArc($x+$w-$r*2, $y+$h-$r*2, $r*2, $r*2, 0, 90); $p.AddArc($x, $y+$h-$r*2, $r*2, $r*2, 90, 90)
  $p.CloseFigure(); $g.FillPath($brush, $p)
}
function Draw($size) {
  $bmp = New-Object System.Drawing.Bitmap $size, $size
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.SmoothingMode = 'AntiAlias'; $g.Clear([System.Drawing.Color]::Transparent)
  $k = $size / 256.0
  $bg = New-Object System.Drawing.Drawing2D.LinearGradientBrush (New-Object System.Drawing.Point 0,0), (New-Object System.Drawing.Point $size,$size), ([System.Drawing.Color]::FromArgb(255,61,214,140)), ([System.Drawing.Color]::FromArgb(255,31,140,90))
  RR $g $bg (8*$k) (8*$k) (240*$k) (240*$k) (56*$k)
  $white = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::White)
  # headphone band
  $pen = New-Object System.Drawing.Pen ([System.Drawing.Color]::White), (18*$k)
  $pen.StartCap = 'Round'; $pen.EndCap = 'Round'
  $g.DrawArc($pen, [single](52*$k), [single](50*$k), [single](152*$k), [single](152*$k), 180, 180)
  $g.DrawLine($pen, [single](52*$k), [single](126*$k), [single](52*$k), [single](150*$k))
  $g.DrawLine($pen, [single](204*$k), [single](126*$k), [single](204*$k), [single](150*$k))
  # ear cups
  RR $g $white (40*$k) (136*$k) (50*$k) (76*$k) (18*$k)
  RR $g $white (166*$k) (136*$k) (50*$k) (76*$k) (18*$k)
  $g.Dispose(); return $bmp
}
$big = Draw 256; $big.Save((Join-Path $out 'icon.png'), [System.Drawing.Imaging.ImageFormat]::Png)
$sizes = 16, 24, 32, 48, 64, 128, 256
$pngs = foreach ($s in $sizes) { $b = Draw $s; $ms = New-Object IO.MemoryStream; $b.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png); ,$ms.ToArray() }
$fs = [IO.File]::Create((Join-Path $out 'icon.ico')); $w = New-Object IO.BinaryWriter $fs
$w.Write([UInt16]0); $w.Write([UInt16]1); $w.Write([UInt16]$sizes.Count)
$offset = 6 + 16 * $sizes.Count
for ($i = 0; $i -lt $sizes.Count; $i++) {
  $s = $sizes[$i]; $d = $pngs[$i]
  $w.Write([byte]($s % 256)); $w.Write([byte]($s % 256)); $w.Write([byte]0); $w.Write([byte]0)
  $w.Write([UInt16]1); $w.Write([UInt16]32); $w.Write([UInt32]$d.Length); $w.Write([UInt32]$offset); $offset += $d.Length
}
foreach ($d in $pngs) { $w.Write($d) }
$w.Close(); "icon done"
