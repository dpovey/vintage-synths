# Says of each file whether Windows accepts its signature, whether it is by the certificate with this thumbprint, and whether it has a time.
#   signatures.ps1 THUMBPRINT FILE...        exit 1 if one falls short
$signer, $files = $args
$bad = 0
foreach ($file in $files) {
    $s = Get-AuthenticodeSignature -LiteralPath $file
    $ok = $s.Status -eq 'Valid' -and $s.SignerCertificate.Thumbprint -eq $signer -and $s.TimeStamperCertificate
    if (-not $ok) { $bad = 1 }
    "$(if ($ok) { 'ok  ' } else { 'FAIL' }) $file, $($s.Status), by $($s.SignerCertificate.Thumbprint), time from $($s.TimeStamperCertificate.Subject)"
}
if (-not $files) { 'FAIL no files'; $bad = 1 }
exit $bad
