include ../scripts/test_run_id.mk
TARGET = cppgm
CPPGM_TEST_APP ?= ../dev/$(TARGET)
CPPGM_HOST_CXX ?= $(CXX)
TEST_DEPS ?= dev-shared-target
TEST ?= tests

.PHONY: all test check ref-test dev-shared-target clean
all: dev-shared-target

dev-shared-target:
	@if [ "$(CPPGM_SKIP_DEV_REBUILD)" != "1" ]; then $(MAKE) -C ../dev $(TARGET) CXX="$(CXX)" CPPGM_HOST_CXX="$(CPPGM_HOST_CXX)"; fi

test: $(TEST_DEPS)
	@if [ -z "$(CPPGM_WINDOWS_LD)" ]; then echo "x86_64-windows: CPPGM_WINDOWS_LD is not set, checking compiles and refusals only"; fi
	@perl ../scripts/run_all_tests_common.pl control_t "$(CPPGM_TEST_APP)" my "$(TEST)"
	@perl ../scripts/compare_results_common.pl control_t ref my "$(TEST)"

ref-test:
	@echo "x86_64-windows controls state their expected output in .ref files."

clean:
	@:

CHECK_RUN = perl ../scripts/run_all_tests_common.pl control_t "$(CPPGM_TEST_APP)" check "$(TEST)"
CHECK_COMPARE = perl ../scripts/compare_results_common.pl control_t ref check "$(TEST)"
include ../scripts/pa_run_check_targets.mk
