defmodule NativeWasmComponents.JsonpathTest do
  use ExUnit.Case, async: true

  @component_path "functions/jsonpath/1.0/jsonpath.wasm"

  @store %{
    "store" => %{
      "book" => [
        %{"title" => "A", "price" => 8, "available" => true},
        %{"title" => "B", "price" => 12, "available" => false}
      ]
    }
  }

  defp run_jsonpath(data, path, output_type) do
    TestHelper.run_component(
      @component_path,
      {"betty-blocks:jsonpath/jsonpath@1.0.0", "jsonpath"},
      [Jason.encode!(data), path, output_type]
    )
  end

  describe "jsonpath component" do
    test "sets the text output" do
      {:ok, output} = run_jsonpath(@store, "$.store.book[0].title", :text)
      assert output == %{text: {:some, ~s("A")}, number: :none, boolean: :none}
    end

    test "sets the number output" do
      {:ok, output} = run_jsonpath(@store, "$.store.book[?(@.price > 10)].price", :number)
      assert output == %{text: :none, number: {:some, "12"}, boolean: :none}
    end

    test "sets the boolean output" do
      {:ok, output} = run_jsonpath(@store, "$..available", :boolean)
      assert output == %{text: :none, number: :none, boolean: {:some, "true"}}
    end

    test "parses data that is a JSON string" do
      {:ok, output} = run_jsonpath(Jason.encode!(@store), "store.book[1].title", :text)
      assert output.text == {:some, ~s("B")}
    end

    test "sets no output when the path does not match" do
      {:ok, output} = run_jsonpath(@store, "$.store.missing", :text)
      assert output == %{text: :none, number: :none, boolean: :none}
    end

    test "fails for an invalid path" do
      assert {:error, "The JSONPath is not valid" <> _} = run_jsonpath(@store, "$.store[", :text)
    end

    test "fails for data that is not an object or an array" do
      assert run_jsonpath(5, "$", :number) ==
               {:error, "The data needs to be an object or an array"}
    end
  end
end
