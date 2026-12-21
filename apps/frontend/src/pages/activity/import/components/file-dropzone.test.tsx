import { fireEvent, render, screen } from "@/test/render";
import i18n from "i18next";
import { describe, expect, it, vi } from "vitest";

import { FileDropzone } from "./file-dropzone";

vi.mock("@/hooks/use-platform", () => ({
  usePlatform: () => ({ isTauri: false, isAndroid: false }),
}));

describe("FileDropzone row", () => {
  it("clears the picker before Change opens it, so the same file can be picked again", () => {
    const file = new File(["date,amount\n"], "statement.csv", { type: "text/csv" });
    const { container } = render(
      <FileDropzone file={file} onFileChange={vi.fn()} accept=".csv" variant="row" />,
    );
    const input = container.querySelector<HTMLInputElement>("input[type=file]");
    if (!input) throw new Error("no file input");
    // jsdom can't hold a picked file's path, so the input stands in for one
    const calls: string[] = [];
    Object.defineProperty(input, "value", {
      configurable: true,
      get: () => "C:\\fakepath\\statement.csv",
      set: (value: string) => calls.push(`value=${value}`),
    });
    input.click = () => calls.push("click");

    fireEvent.click(
      screen.getByRole("button", { name: i18n.t("activity:import.phone.upload.changeFile") }),
    );

    expect(calls).toEqual(["value=", "click"]);
  });
});

describe("native import file dropzone", () => {
  it("accepts replacement files while idle or loading", () => {
    const onFileChange = vi.fn();
    const file = new File(["synthetic"], "test.csv");
    const { container, rerender } = render(
      <FileDropzone accept=".csv" file={null} onFileChange={onFileChange} />,
    );
    const drop = (value = file) =>
      fireEvent.drop(container.firstChild!, { dataTransfer: { files: [value] } });
    drop();
    expect(onFileChange).toHaveBeenCalledWith(file);
    onFileChange.mockClear();
    rerender(<FileDropzone accept=".csv" file={null} isLoading onFileChange={onFileChange} />);
    drop();
    expect(onFileChange).toHaveBeenCalledExactlyOnceWith(file);
    onFileChange.mockClear();
    rerender(<FileDropzone accept=".csv" file={file} onFileChange={onFileChange} />);
    const replacement = new File(["replacement"], "second.csv");
    drop(replacement);
    expect(onFileChange).toHaveBeenCalledExactlyOnceWith(replacement);
  });

  it("removes the selected file", () => {
    const onFileChange = vi.fn();
    render(
      <FileDropzone
        accept=".csv"
        file={new File(["synthetic"], "test.csv")}
        onFileChange={onFileChange}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: "Remove File" }));
    expect(onFileChange).toHaveBeenCalledWith(null);
  });
});
