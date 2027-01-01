#!/usr/bin/perl
# x86_64-pc-windows-msvc controls. A fixture is a source with a caller half and,
# under -DCALLEE, a callee half. Both are always compiled to COFF; linking and
# running need CPPGM_WINDOWS_LD (see the suite's README.md).
use strict;
use warnings;
use Cwd qw(getcwd);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin;
use Text::ParseWords qw(shellwords);
use lib $FindBin::Bin;
use CppgmBackendFixture qw(backend_tests backend_expectation read_bytes);
use CppgmBatchWorker qw(run_command_capture);

my $target = 'x86_64-windows';
if (@ARGV && $ARGV[0] eq '--list')
{
	shift @ARGV;
	print "$_\n" for backend_tests($target, @ARGV);
	exit 0;
}
die "Usage: check_x86_64_windows.pl <cppgm> <fixture>\n" if @ARGV != 2;
my ($compiler, $test) = @ARGV;
$compiler = File::Spec->rel2abs($compiler);
my $source = File::Spec->rel2abs($test);
(my $base = $test) =~ s/\.t\z//;
my $expect = backend_expectation($test, $target);
for my $key (keys %$expect)
{
	die "$test: unknown expectation '$key'\n"
		unless $key =~ /\A(?:language|flags|peer_flags|refuse|run|exit|caller|lacks|precompiled)\z/;
}
my $c = ($expect->{language} // 'c++') eq 'c';
my @language = $c ? ('-x', 'c') : ('-x', 'c++', '-std=c++20');
my @triple = ('--target=x86_64-pc-windows-msvc');
my @flags = @{$expect->{flags} // []};
my $directory = tempdir('cppgm-win64-XXXXXX', TMPDIR => 1, CLEANUP => 1);
my $commands = 0;
# Every half starts with this header, read as text unless told otherwise.
my $header = $expect->{precompiled};
push @flags, '-include', $header if defined($header);

# Runs a command that has to exit with the given status. Returns its stdout and stderr.
sub run
{
	my ($expected, @args) = @_;
	my $log = "$directory/" . $commands++;
	my %outcome;
	my $status = run_command_capture(cmd => \@args, stdout => "$log.stdout", stderr => "$log.stderr",
		timeout => 60, outcome => \%outcome);
	my ($stdout, $stderr) = (read_bytes("$log.stdout"), read_bytes("$log.stderr"));
	die "@args: expected exit $expected, got $status\n$stdout$stderr"
		if $status != $expected || $outcome{signal} || $outcome{timed_out};
	return ($stdout, $stderr);
}

if (defined($expect->{refuse}))
{
	my (undef, $stderr) = run(1, $compiler, @triple, '-fms-extensions', @flags, @language,
		'-c', $source, '-o', "$directory/refused.obj");
	die "$test: the error does not say '$expect->{refuse}':\n$stderr"
		if index($stderr, $expect->{refuse}) < 0;
	print "x86_64-windows refusal passed\n";
	exit 0;
}

# A half is compiled by urc at -O0 or -O2, or by the peer compiler.
my @peer = shellwords($ENV{CPPGM_WINDOWS_CXX} // '');
my %halves = (caller => [], callee => ['-DCALLEE']);
my $peer_caller = ($expect->{caller} // '') eq 'clang';
my %object;

sub urc_half
{
	my ($level, $half) = @_;
	my $object = "urc$level.$half.obj";
	run(0, $compiler, @triple, '-fms-extensions', '-fno-exceptions', '-fno-rtti', @flags, @language,
		"-O$level", @{$halves{$half}}, '-c', $source, '-o', "$directory/$object");
	my $bytes = read_bytes("$directory/$object");
	# An x86-64 machine field, in a plain or a /bigobj header.
	die "$test: urc -O$level did not write an x86-64 COFF object\n"
		unless $bytes =~ /\A(?:\x64\x86|\0\0\xff\xff..\x64\x86)/s;
	for my $text (@{$expect->{lacks} // []})
	{
		die "$test: the $half object at -O$level holds '$text'\n" if index($bytes, $text) >= 0;
	}
	$object{"urc$level"}{$half} = $object;
}

for my $level (0, 2)
{
	urc_half($level, 'callee');
	urc_half($level, 'caller') unless $peer_caller;
}

# The saved header must lead to the same object as its text, and must not be
# used under options that change its meaning. Only urc for Windows saves one.
my $on_windows = $^O =~ /\A(?:msys|cygwin|MSWin32)\z/;
if (defined($header) && $on_windows)
{
	my @plain = @{$expect->{flags} // []};
	for my $level (0, 2)
	{
		my @options = (@triple, '-fms-extensions', '-fno-exceptions', '-fno-rtti', @plain, "-O$level");
		my $saved = "$directory/header$level.pch";
		run(0, $compiler, @options, '-x', 'c++-header', '-std=c++20', $header, '-o', $saved);
		for my $half (sort keys %halves)
		{
			my $object = "$directory/saved$level.$half.obj";
			my $compile = sub
			{
				my (undef, $stderr) = run(0, $compiler, '-include-pch', $saved, @options, @_, @language,
					'-c', $source, '-o', $object);
				die "$test: the $half half at -O$level differs with the saved header\n"
					if read_bytes($object) ne read_bytes("$directory/urc$level.$half.obj");
				return index($stderr, 'not used') < 0;
			};
			# A half with a definition of its own cannot use the saved header.
			my $used = $compile->(@{$halves{$half}});
			die "$test: the saved header was " . ($used ? '' : 'not ') . "used for the $half half at -O$level\n"
				if $used != !@{$halves{$half}};
		}
	}
}

my $linker = $ENV{CPPGM_WINDOWS_LD} // '';
my @runner = shellwords($ENV{CPPGM_WINDOWS_RUNNER} // '');
my $runnable = @runner || $on_windows;
# Rewrite the .ref from the program that the peer compiler makes of both halves.
my $update = ($ENV{CPPGM_WINDOWS_UPDATE_REF} // '') eq '1';
die "CPPGM_WINDOWS_UPDATE_REF needs CPPGM_WINDOWS_LD, CPPGM_WINDOWS_CXX and a way to run\n"
	if $update && ($linker eq '' || !@peer || !$runnable);
if ($linker eq '' || !($expect->{run} // 1) || ($peer_caller && !@peer))
{
	print "x86_64-windows control passed (compiled)\n";
	exit 0;
}

if (@peer)
{
	for my $half (sort keys %halves)
	{
		my $object = "clang.$half.obj";
		run(0, @peer, @triple, '-fms-compatibility-version=19.50', ($c ? ('-x', 'c') : ('-x', 'c++', '-std=c++20')),
			'-w', '-O1', (defined($header) ? ('-include', $header) : ()), @{$expect->{peer_flags} // []}, @{$halves{$half}}, '-c', $source, '-o', "$directory/$object");
		$object{clang}{$half} = $object;
	}
}

my @pairs = $update ? (['clang', 'clang']) : ();
for my $level (0, 2)
{
	my $urc = "urc$level";
	push @pairs, [$urc, $urc] unless $peer_caller;
	next if !@peer;
	push @pairs, ['clang', $urc];
	push @pairs, [$urc, 'clang'] unless $peer_caller;
}

# Link and run inside the temporary directory, so that no file argument is a path.
my @libraries = map { "-libpath:$_" } grep { $_ ne '' } split(/;/, $ENV{CPPGM_WINDOWS_LIB} // '');
my @defaults = map { "-defaultlib:$_" } qw(msvcrt ucrt vcruntime legacy_stdio_definitions kernel32);
my $reference = File::Spec->rel2abs("$base.ref");
my $output;
if (!$update)
{
	($output = read_bytes($reference)) =~ s/\r\n/\n/g;
}
my $start = getcwd();
chdir($directory) or die "chdir $directory: $!\n";
for my $pair (@pairs)
{
	my ($caller, $callee) = @$pair;
	my $program = "$caller-$callee.exe";
	{
		# Git Bash would rewrite the linker's options as if they were paths.
		local $ENV{MSYS2_ARG_CONV_EXCL} = '*';
		run(0, $linker, '-nologo', "-out:$program", '-subsystem:console', $object{$caller}{caller},
			$object{$callee}{callee}, @libraries, @defaults);
	}
	next if !$runnable;
	my ($stdout) = run($expect->{exit} // 0, @runner, "./$program");
	$stdout =~ s/\r\n/\n/g;
	if (!defined($output))
	{
		open(my $file, '>:raw', $reference) or die "write $reference: $!\n";
		print {$file} $stdout;
		close($file) or die "close $reference: $!\n";
		$output = $stdout;
	}
	die "$test: output of the $caller caller with the $callee callee differs\n--- expected\n$output--- got\n$stdout"
		if $stdout ne $output;
}
chdir($start) or die "chdir $start: $!\n";
print 'x86_64-windows control passed (', ($runnable ? 'ran' : 'linked'), ")\n";
