#!/usr/bin/perl
# x86_64-pc-windows-msvc controls. A fixture is a source with a caller half and,
# under -DCALLEE, a callee half. Both are always compiled to COFF; linking and
# running need CPPGM_WINDOWS_LD (see the suite's README.md).
use strict;
use warnings;
use Cwd qw(getcwd);
use File::Copy qw(copy);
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
		unless $key =~ /\A(?:language|flags|peer_flags|refuse|run|exit|cpu|caller|lacks|precompiled|steps|host)\z/;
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

my $on_windows = $^O =~ /\A(?:msys|cygwin|MSWin32)\z/;
if (($expect->{host} // '') eq 'windows' && !$on_windows)
{
	print "x86_64-windows control skipped (needs a Windows host)\n";
	exit 0;
}

sub write_bytes
{
	my ($mode, $path, $bytes) = @_;
	open(my $file, "$mode:raw", $path) or die "write $path: $!\n";
	print {$file} $bytes;
	close($file) or die "close $path: $!\n";
}

# A sequence of commands and checks, in a copy of the folder beside the fixture.
sub steps
{
	opendir(my $folder, "$base.d") or die "$base.d: $!\n";
	for my $name (grep { -f "$base.d/$_" } readdir($folder))
	{
		copy("$base.d/$name", "$directory/$name") or die "copy $name: $!\n";
	}
	closedir($folder);
	my $start = getcwd();
	chdir($directory) or die "chdir $directory: $!\n";
	# Git Bash would rewrite options that start with "/" as if they were paths.
	local $ENV{MSYS2_ARG_CONV_EXCL} = '*';
	# The full path of the folder, as the compiler knows it: $here in a written file.
	my $root = $^O =~ /\A(?:msys|cygwin)\z/ ? `cygpath -am .` : getcwd();
	chomp($root);
	my $number = 0;
	for my $step (@{$expect->{steps}})
	{
		my $where = "$test: step " . ++$number;
		if (my $args = $step->{urc})
		{
			local @ENV{keys %{$step->{env} // {}}} = values %{$step->{env} // {}};
			my $program = defined($step->{program}) ? "./$step->{program}" : $compiler;
			my $here = getcwd();
			chdir($step->{in} // '.') or die "$where: $step->{in}: $!\n";
			my $output = join('', run($step->{status} // 0, $program, @$args));
			chdir($here) or die "chdir $here: $!\n";
			for my $text (@{$step->{says} // []})
			{
				die "$where: the output does not say '$text':\n$output" if index($output, $text) < 0;
			}
			for my $text (@{$step->{silent} // []})
			{
				die "$where: the output says '$text':\n$output" if index($output, $text) >= 0;
			}
		}
		elsif (defined($step->{write}))
		{
			(my $text = $step->{text}) =~ s/\$here\b/$root/g;
			write_bytes('>', $step->{write}, $text);
		}
		elsif (defined($step->{append}))
		{
			write_bytes('>>', $step->{append}, $step->{text});
		}
		elsif (my $pair = $step->{copy})
		{
			my ($from, $to) = @$pair;
			copy($from eq '$urc' ? $compiler : $from, $to) or die "$where: copy $from: $!\n";
			chmod(0755, $to);
		}
		elsif (defined($step->{folder}))
		{
			mkdir($step->{folder}) or die "$where: $step->{folder}: $!\n";
		}
		elsif (defined($step->{remove}))
		{
			unlink($step->{remove}) or die "$where: remove $step->{remove}: $!\n";
		}
		elsif (my $cut = $step->{cut})
		{
			truncate($cut->[0], $cut->[1]) or die "$where: truncate $cut->[0]: $!\n";
		}
		elsif (defined($step->{redate}))
		{
			my $time = (stat($step->{redate}))[9] - 3600;
			utime($time, $time, $step->{redate}) or die "$where: $step->{redate}: $!\n";
		}
		elsif ($pair = $step->{same} // $step->{differ})
		{
			my $equal = read_bytes($pair->[0]) eq read_bytes($pair->[1]);
			die "$where: @$pair " . ($equal ? 'are the same' : 'differ') . "\n"
				if $equal != defined($step->{same});
		}
		elsif (my $list = $step->{holds} // $step->{lacks})
		{
			my ($file, @texts) = @$list;
			my $bytes = read_bytes($file);
			for my $text (@texts)
			{
				die "$where: $file " . (defined($step->{holds}) ? 'does not hold' : 'holds') . " '$text'\n"
					if (index($bytes, $text) >= 0) != defined($step->{holds});
			}
		}
		elsif (defined($step->{absent}))
		{
			die "$where: $step->{absent} exists\n" if -e $step->{absent};
		}
		else
		{
			die "$where: unknown step\n";
		}
	}
	chdir($start) or die "chdir $start: $!\n";
}

if (defined($expect->{steps}))
{
	steps();
	print "x86_64-windows steps passed\n";
	exit 0;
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
	# A trusted file serves although the header is now another one, which the
	# source includes again.
	my $copy = "$directory/trusted.h";
	my $write = sub
	{
		unlink $copy;
		open my $out, '>:raw', $copy or die "$copy: $!\n";
		print $out "#pragma once\n", @_;
		close $out or die "$copy: $!\n";
	};
	my @options = (@triple, '-fms-extensions', '-fno-exceptions', '-fno-rtti', @plain, '-O2');
	my @unit = ('-include-pch', "$copy.pch", '-include', $copy, @options, @language,
		'-c', $source, '-o', "$directory/trusted.obj");
	$write->(read_bytes($header));
	run(0, $compiler, @options, '-x', 'c++-header', '-std=c++20', $copy, '-o', "$copy.pch");
	$write->("#error changed\n");
	my (undef, $stderr) = run(0, $compiler, '-Xclang', '-fno-validate-pch', @unit);
	die "$test: the trusted header was not used\n" if index($stderr, 'not used') >= 0;
	die "$test: the trusted header leads to another object\n"
		if read_bytes("$directory/trusted.obj") ne read_bytes("$directory/urc2.caller.obj");
	(undef, $stderr) = run(1, $compiler, @unit);
	die "$test: the changed header was not noticed\n" if index($stderr, 'changed; reading') < 0;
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
my $skipped;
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
	# A program for more than the baseline CPU says so and does nothing else.
	if (defined($expect->{cpu}) && $stdout eq "no $expect->{cpu}\n")
	{
		$skipped = "the CPU lacks $expect->{cpu}";
		next;
	}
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
print 'x86_64-windows control passed (',
	($skipped ? "linked, not run: $skipped" : $runnable ? 'ran' : 'linked'), ")\n";
