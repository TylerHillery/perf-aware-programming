CC = clang
PROGRAM ?= waste_add
ARGS ?=
.DEFAULT_GOAL := debug-build

.PHONY: setup debug-build release sanitize run run-release run-sanitize debug debug-release asm format format-check tidy

setup:
	CC=$(CC) cmake --preset debug

debug-build: setup
	cmake --build build/debug --target $(PROGRAM)

release:
	CC=$(CC) cmake --preset release
	cmake --build build/release --target $(PROGRAM)

sanitize:
	CC=$(CC) cmake --preset sanitize
	cmake --build build/sanitize --target $(PROGRAM)

run: debug-build
	./build/debug/$(PROGRAM) $(ARGS)

run-release: release
	./build/release/$(PROGRAM) $(ARGS)

run-sanitize: sanitize
	./build/sanitize/$(PROGRAM) $(ARGS)

debug: debug-build
	lldb -- ./build/debug/$(PROGRAM) $(ARGS)

debug-release: release
	lldb -- ./build/release/$(PROGRAM) $(ARGS)

asm:
	mkdir -p build/asm
	$(CC) -std=c17 -O2 -g -S scratch/$(PROGRAM).c -o build/asm/$(PROGRAM).s
	@echo "Assembly: build/asm/$(PROGRAM).s"

format:
	find scratch -type f \( -name '*.c' -o -name '*.h' \) -exec clang-format -i {} +

format-check:
	find scratch -type f \( -name '*.c' -o -name '*.h' \) -exec clang-format --dry-run --Werror {} +

tidy: setup
	find scratch -type f -name '*.c' -exec clang-tidy -p build/debug {} +
