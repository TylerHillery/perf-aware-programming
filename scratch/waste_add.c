__attribute__((noinline)) int add(int a, int b) { return a + b; }

int main(void) { return add(1234, 5678) != 6912; }
