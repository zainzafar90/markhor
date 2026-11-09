/* ported from T3 Code packages/shared/src/changedFileKind.ts */
const TEST_NAME =
  /(\.(test|spec|e2e|eval)\.[^.]+$|_(test|spec)\.[^.]+$|^test_.+\.py$|^conftest\.py$|^(vitest|jest)\.setup\.[^.]+$)/i;

/* case-sensitive: FooTest.java is a test, Latest.java is not */
const CLASS_TEST_NAME = /(Tests?|Spec)\.(java|kt|kts|scala|groovy|cs|php|swift|m)$/;

const MOCK_NAME =
  /(\.snap$|\.(mocks?|fixtures?|stubs?|fakes?)\.[^.]+$|^(mocks?|fixtures?|stubs?|fakes?)([-_.A-Z]|$))/;

const SUPPORT_DIRS = new Set([
  "__tests__",
  "__test__",
  "__fixtures__",
  "__mocks__",
  "__snapshots__",
  "cypress",
  "e2e",
  "evals",
  "fakes",
  "fixture",
  "fixtures",
  "mock",
  "mocks",
  "spec",
  "specs",
  "stubs",
  "test",
  "testdata",
  "tests",
]);

/* tests, mocks and fixtures, from the path alone */
export function isTestFile(path: string): boolean {
  const segments = path.replaceAll("\\", "/").split("/");
  const name = segments.pop() ?? "";

  return (
    TEST_NAME.test(name) ||
    CLASS_TEST_NAME.test(name) ||
    MOCK_NAME.test(name) ||
    segments.some((dir) => SUPPORT_DIRS.has(dir.toLowerCase()))
  );
}
