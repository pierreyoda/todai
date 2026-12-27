import { relative } from "node:path";
import type {
  FullConfig,
  Reporter,
  Suite,
  TestCase,
  TestResult,
} from "@playwright/test/reporter";

const SLOWEST = 10;

const seconds = (ms: number): string => `${(ms / 1000).toFixed(1)}s`;

const nameOf = ({ location, title }: TestCase): string =>
  `${relative(import.meta.dirname, location.file)}:${location.line} › ${title}`;

/** For the logs of the CI, where `github` alone says nothing before the end: each test as it ends, then the slowest. */
export default class ProgressReporter implements Reporter {
  #total = 0;
  #startedAt = 0;
  #done: { name: string; duration: number }[] = [];

  printsToStdio() {
    return true;
  }

  onBegin(config: FullConfig, suite: Suite) {
    this.#total = suite.allTests().length;
    this.#startedAt = Date.now();
    console.log(`Running ${this.#total} tests, ${config.workers} at a time`);
  }

  onTestEnd(test: TestCase, { duration, status }: TestResult) {
    const name = nameOf(test);
    this.#done.push({ name, duration });
    const percent = Math.floor((this.#done.length / this.#total) * 100);
    const outcome = status === "passed" ? "" : ` ${status.toUpperCase()}`;
    console.log(
      `${String(percent).padStart(3)}% ${seconds(duration).padStart(6)}${outcome} ${name}`,
    );
  }

  onEnd() {
    const slowest = this.#done
      .toSorted((a, b) => b.duration - a.duration)
      .slice(0, SLOWEST);
    console.log(
      `\n${this.#done.length} tests in ${seconds(Date.now() - this.#startedAt)}. The slowest:`,
    );
    for (const { name, duration } of slowest)
      console.log(`${seconds(duration).padStart(7)} ${name}`);
  }
}
