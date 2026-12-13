module signature_tb;
    logic clk = 0, reset = 0, valid = 0, bit_in = 0;
    wire [3:0] state;
    signature dut (.clk(clk), .reset(reset), .valid(valid), .bit_in(bit_in), .state(state));
    always #5 clk = ~clk;

    function automatic logic [3:0] divide(input logic [7:0] word);
        logic [11:0] remainder;
        remainder = {word, 4'b0};
        for (int top = 11; top >= 4; top--)
            if (remainder[top]) remainder = remainder ^ (12'h013 << (top - 4));
        return remainder[3:0];
    endfunction

    task automatic tick(input logic rst, enable, datum);
        @(negedge clk);
        reset = rst;
        valid = enable;
        bit_in = datum;
        @(posedge clk);
        #1;
    endtask

    initial begin
        logic [3:0] expected;
        for (int word = 0; word < 256; word++) begin
            tick(1, 1, 1);
            if (state !== 0) $fatal(1, "reset must override valid");
            for (int shift = 7; shift >= 0; shift--) begin
                tick(0, 1, word[shift]);
                expected = state;
                tick(0, 0, ~word[shift]);
                if (state !== expected) $fatal(1, "state changed without valid");
            end
            if (state !== divide(word[7:0]))
                $fatal(1, "signature mismatch for %h", word[7:0]);
        end
        $display("256 signatures, 2048 stalled cycles, 256 resets: PASS");
        $finish;
    end
endmodule
