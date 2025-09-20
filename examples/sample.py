#!/usr/bin/env python3
"""
Sample Python code for testing Clikeyrs debug functionality

This file contains various Python constructs to demonstrate
fallback parsing capabilities for non-AST languages.
"""

import asyncio
import json
from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from typing import List, Dict, Optional, Union, Generic, TypeVar
from collections import defaultdict
from pathlib import Path

# Type variables for generic classes
T = TypeVar('T')
K = TypeVar('K')
V = TypeVar('V')

class ProcessorInterface(ABC):
    """Abstract base class for data processors."""

    @abstractmethod
    def process(self, data: List[T]) -> List[str]:
        """Process the given data."""
        pass

    @abstractmethod
    def validate(self, item: T) -> bool:
        """Validate a single data item."""
        pass

@dataclass
class ProcessorConfig:
    """Configuration for data processors."""
    max_items: int = 1000
    enable_caching: bool = True
    output_format: str = "json"
    timeout_seconds: float = 30.0
    error_handlers: Dict[str, callable] = field(default_factory=dict)

class DataProcessor(ProcessorInterface, Generic[T]):
    """Generic data processor with caching and error handling."""

    def __init__(self, config: Optional[ProcessorConfig] = None):
        self.config = config or ProcessorConfig()
        self.cache: Dict[str, List[str]] = {}
        self.stats = {
            'processed': 0,
            'errors': 0,
            'cache_hits': 0
        }
        self._setup_error_handlers()

    def _setup_error_handlers(self) -> None:
        """Initialize default error handlers."""
        self.config.error_handlers.update({
            'validation_error': self._handle_validation_error,
            'processing_error': self._handle_processing_error,
            'timeout_error': self._handle_timeout_error
        })

    def _handle_validation_error(self, error: Exception, item: T) -> str:
        """Handle validation errors."""
        self.stats['errors'] += 1
        return f"Validation failed for item: {item} - {error}"

    def _handle_processing_error(self, error: Exception, item: T) -> str:
        """Handle processing errors."""
        self.stats['errors'] += 1
        return f"Processing failed for item: {item} - {error}"

    def _handle_timeout_error(self, error: Exception) -> str:
        """Handle timeout errors."""
        self.stats['errors'] += 1
        return f"Operation timed out: {error}"

    def process(self, data: List[T]) -> List[str]:
        """Process a list of data items."""
        if not data:
            return []

        # Check cache first
        cache_key = self._generate_cache_key(data)
        if self.config.enable_caching and cache_key in self.cache:
            self.stats['cache_hits'] += 1
            return self.cache[cache_key]

        results = []
        for idx, item in enumerate(data):
            try:
                if self.validate(item):
                    processed = self._process_single_item(item, idx)
                    results.append(processed)
                    self.stats['processed'] += 1
                else:
                    error_msg = f"Validation failed for item at index {idx}"
                    results.append(self.config.error_handlers['validation_error'](
                        ValueError(error_msg), item
                    ))
            except Exception as e:
                error_result = self.config.error_handlers['processing_error'](e, item)
                results.append(error_result)

        # Cache results
        if self.config.enable_caching:
            self.cache[cache_key] = results

        return results

    def _process_single_item(self, item: T, index: int) -> str:
        """Process a single data item."""
        return f"Processed item {index}: {self._format_item(item)}"

    def _format_item(self, item: T) -> str:
        """Format an item for output."""
        if isinstance(item, dict):
            return json.dumps(item, indent=2)
        elif isinstance(item, (list, tuple)):
            return f"[{', '.join(str(x) for x in item)}]"
        else:
            return str(item)

    def _generate_cache_key(self, data: List[T]) -> str:
        """Generate a cache key for the given data."""
        return f"data_{len(data)}_{hash(str(data))}"

    def validate(self, item: T) -> bool:
        """Validate a single data item."""
        return item is not None and str(item).strip() != ""

    def get_stats(self) -> Dict[str, int]:
        """Get processing statistics."""
        return self.stats.copy()

    def clear_cache(self) -> None:
        """Clear the processing cache."""
        self.cache.clear()

class StringProcessor(DataProcessor[str]):
    """Specialized processor for string data."""

    def validate(self, item: str) -> bool:
        """Validate string items."""
        return super().validate(item) and len(item) <= self.config.max_items

    def _format_item(self, item: str) -> str:
        """Format string items with special handling."""
        if len(item) > 50:
            return f"{item[:47]}..."
        return item.upper()

class NumericProcessor(DataProcessor[Union[int, float]]):
    """Specialized processor for numeric data."""

    def __init__(self, config: Optional[ProcessorConfig] = None, min_value: float = 0):
        super().__init__(config)
        self.min_value = min_value

    def validate(self, item: Union[int, float]) -> bool:
        """Validate numeric items."""
        return super().validate(item) and isinstance(item, (int, float)) and item >= self.min_value

    def _format_item(self, item: Union[int, float]) -> str:
        """Format numeric items."""
        if isinstance(item, float):
            return f"{item:.2f}"
        return str(item)

def analyze_data(data: Optional[List]) -> Dict[str, Union[str, int]]:
    """Analyze data and return insights."""
    if not data:
        return {"status": "empty", "count": 0, "insight": "No data to analyze"}

    analysis = {
        "count": len(data),
        "types": defaultdict(int),
        "insights": []
    }

    # Analyze data types
    for item in data:
        item_type = type(item).__name__
        analysis["types"][item_type] += 1

    # Generate insights
    if analysis["count"] == 1:
        analysis["insights"].append("Single item dataset")
    elif analysis["count"] > 1000:
        analysis["insights"].append("Large dataset detected")

    if len(analysis["types"]) == 1:
        analysis["insights"].append("Homogeneous data types")
    else:
        analysis["insights"].append("Mixed data types")

    return dict(analysis)

async def async_process_file(file_path: str) -> Dict[str, any]:
    """Asynchronously process a file."""
    path = Path(file_path)

    if not path.exists():
        raise FileNotFoundError(f"File not found: {file_path}")

    # Simulate async file processing
    await asyncio.sleep(0.1)

    try:
        with path.open('r') as file:
            content = file.read()

        processor = StringProcessor()
        lines = content.split('\n')
        results = processor.process(lines)

        return {
            "file_path": str(path),
            "line_count": len(lines),
            "processed_results": results[:5],  # First 5 results
            "stats": processor.get_stats()
        }

    except Exception as e:
        return {
            "file_path": str(path),
            "error": str(e),
            "success": False
        }

def create_sample_data() -> Dict[str, List]:
    """Create sample data for testing."""
    return {
        "strings": ["hello", "world", "python", "programming", "test"],
        "numbers": [1, 2.5, 3, 4.7, 5],
        "mixed": ["text", 42, 3.14, True, None],
        "complex": [
            {"name": "Alice", "age": 30},
            {"name": "Bob", "age": 25},
            {"name": "Charlie", "age": 35}
        ]
    }

def main():
    """Main demonstration function."""
    print("=== Python Data Processor Demo ===")

    # Create sample data
    sample_data = create_sample_data()

    # Process different data types
    for data_type, data in sample_data.items():
        print(f"\nProcessing {data_type}:")
        print(f"  Data: {data}")

        # Analyze data
        analysis = analyze_data(data)
        print(f"  Analysis: {analysis}")

        # Process with appropriate processor
        if data_type == "strings":
            processor = StringProcessor()
        elif data_type == "numbers":
            processor = NumericProcessor()
        else:
            processor = DataProcessor()

        results = processor.process(data)
        print(f"  Results: {results[:3]}...")  # Show first 3 results
        print(f"  Stats: {processor.get_stats()}")

if __name__ == "__main__":
    main()
