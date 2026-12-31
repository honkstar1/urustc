"""Create an empty benchmark-badges tree with cppgm's unmeasured SVGs."""
import argparse
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'validation/suite/scripts'))
import benchmark_hosts
import internal_cpp_benchmarks
import internal_test_badges
import library_benchmark_badges as library
import publish_backend_benchmarks
import wasm_benchmark_results


def initialize(root):
    root.mkdir()
    internal_test_badges.seed_pending(root / 'internal-tests')
    library.public_badges(root)
    for suite in ('index-cpp', 'boost/o3', 'godot', 'simdjson', 'internal'):
        directory = root / suite
        directory.mkdir(parents=True)
        if suite == 'internal':
            # The upstream seed command also imports historical cppgm measurements.
            internal_cpp_benchmarks.badges(directory)
        else:
            library.library_badges(directory, suite)
            benchmark_hosts.library_index(directory, f'{suite} benchmark hosts')
    wasm_benchmark_results.seed(root)
    publish_backend_benchmarks.seed(root)
    library.rust_badges(root)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('directory', type=Path)
    initialize(parser.parse_args().directory)
