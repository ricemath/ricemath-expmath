use strict;
use warnings;
for my $f (glob 'perl/t/1[2-7]-*.t') {
    open my $in, '<', $f or die; local $/; my $t = <$in>; close $in;
    $t =~ s{"\$Bin/\.\./\.\./tests/fixtures/\$file"}{File::Spec->catfile( \$Bin, 'fixtures', \$file )}g;
    $t =~ s{"\$Bin/\.\./\.\./tests/fixtures/cases\.tsv"}{File::Spec->catfile( \$Bin, 'fixtures', 'cases.tsv' )}g;
    $t =~ s{"\$Bin/\.\./\.\./tests/data/farey\.tsv"}{File::Spec->catfile( \$Bin, 'fixtures', 'data', 'farey.tsv' )}g;
    $t =~ s{"\$Bin/\.\./\.\./tests/\$file"}{File::Spec->catfile( \$Bin, 'fixtures', split m{/}xms, \$file )}g;
    $t =~ s{'fixtures/cases}{'cases}g;
    $t =~ s{"cases\.tsv", "cases_f32\.tsv"}{'cases.tsv', 'cases_f32.tsv'}g;
    $t =~ s{^use FindBin}{use File::Spec;\nuse FindBin}m if $t !~ /use File::Spec/;
    open my $out, '>', $f or die; print $out $t; close $out;
}
