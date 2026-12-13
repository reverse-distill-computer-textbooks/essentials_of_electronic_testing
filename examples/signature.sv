// Serial one-bit input compactor; synchronous reset and explicit valid.
module signature (
    input logic clk, reset, valid, bit_in,
    output logic [3:0] state
);
    logic feedback;
    assign feedback = state[3] ^ bit_in;
    always_ff @(posedge clk)
        if (reset) state <= '0;
        else if (valid) state <= {state[2:0], 1'b0} ^ (feedback ? 4'h3 : 4'h0);
endmodule
