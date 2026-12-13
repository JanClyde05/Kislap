# Fills site\ with what index.html needs beside itself: the fonts, the icon, and a small file
# that tells the page what the installer is: its version, its size and its SHA-256
# (site\downloads\info.js, from dist\setup\Kislap-Setup.exe, which tools\make_setup.ps1 makes).
#
# The installer itself is not put on the website. Netlify counts every megabyte it sends
# against the month, and a few dozen downloads of 170 MB would use the month up. The
# installer is on GitHub, as a release (tools\publish_installer.py), and the button of the
# page asks for it there.
#
# The pictures of the page (site\pictures\) and its film (site\media\kislap-trailer.mp4) are
# kept in the folder: tools\make_site_pictures.py makes them again when the application has
# changed.
# The folder is then the whole website: drag it on to Netlify, or deploy it with
#   npx --yes netlify-cli deploy --prod --dir site --site <the id of the site>
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$site = Join-Path $root 'site'
foreach ($folder in 'pictures', 'fonts', 'downloads', 'media') {
    New-Item -ItemType Directory -Force -Path (Join-Path $site $folder) | Out-Null
}
Copy-Item (Join-Path $root 'assets\logo\kislap-icon.png') (Join-Path $site 'pictures') -Force
foreach ($font in 'PlusJakartaSans-Regular', 'PlusJakartaSans-Medium', 'PlusJakartaSans-SemiBold', 'PlusJakartaSans-Bold', 'JetBrainsMono-Medium') {
    Copy-Item (Join-Path $root "assets\fonts\$font.ttf") (Join-Path $site 'fonts') -Force
}
Copy-Item (Join-Path $root 'assets\fonts\PlusJakartaSans-OFL.txt') (Join-Path $site 'fonts') -Force
Copy-Item (Join-Path $root 'assets\fonts\JetBrainsMono-OFL.txt') (Join-Path $site 'fonts') -Force
# What an earlier website handed out itself.
foreach ($old in 'downloads\Kislap-Setup.zip', 'downloads\Kislap-Setup.exe', 'media\kislap-tour.mp4') {
    Remove-Item (Join-Path $site $old) -Force -ErrorAction SilentlyContinue
}

# The version is the one the application is built with.
$version = (Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version\s*=\s*"([^"]+)"').Matches[0].Groups[1].Value
$setup = Join-Path $root 'dist\setup\Kislap-Setup.exe'
$info = Join-Path $site 'downloads\info.js'
if (Test-Path $setup) {
    $file = Get-Item $setup
    $hash = (Get-FileHash $setup -Algorithm SHA256).Hash.ToLower()
    $date = $file.LastWriteTime.ToString('d MMMM yyyy', [System.Globalization.CultureInfo]::InvariantCulture)
    $text = "window.KISLAP = { version: `"$version`", size: $($file.Length), sha256: `"$hash`", date: `"$date`" };`n"
    [System.IO.File]::WriteAllText($info, $text, (New-Object System.Text.UTF8Encoding($false)))
    Write-Host "The installer: version $version, $([math]::Round($file.Length / 1MB)) MB, SHA-256 $hash"
} else {
    [System.IO.File]::WriteAllText($info, "window.KISLAP = { version: `"$version`" };`n", (New-Object System.Text.UTF8Encoding($false)))
    Write-Host 'dist\setup\Kislap-Setup.exe is not there: the page cannot say what the installer is until tools\make_setup.ps1 has run.'
}
foreach ($needed in 'pictures\hero.webp', 'pictures\club.webp', 'pictures\kisla-live.png', 'media\kislap-trailer.mp4') {
    if (-not (Test-Path (Join-Path $site $needed))) {
        Write-Host "site\$needed is missing: tools\make_site_pictures.py makes it."
    }
}
Write-Host "The website is in $site"
