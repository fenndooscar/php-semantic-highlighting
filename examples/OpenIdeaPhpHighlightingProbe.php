<?php

#[Label('sample')]
#[ExampleTag(label: 'demo')]
final class OpenIdeaPhpHighlightingProbe
{
    public function __construct(public int $id, string $regular) {}

    public function run(string $ordinary): void
    {
        $this->send(message: $ordinary);
    }

    private function send(string $message): void {}
}
