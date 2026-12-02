defmodule NativeWasmComponents.RaiseErrorTest do
  use ExUnit.Case, async: true

  @component_path "functions/raise-error/1.0/raise_error.wasm"

  defp run_raise_error(error_message) do
    TestHelper.run_component(
      @component_path,
      {"betty-blocks:raise-error/raise-error@1.0.0", "raise-error"},
      [error_message]
    )
  end

  describe "raise-error component" do
    test "fails with the error message" do
      assert run_raise_error("Something went wrong") == {:error, "Something went wrong"}
    end

    test "fails with an empty error message" do
      assert run_raise_error("") == {:error, ""}
    end
  end
end
